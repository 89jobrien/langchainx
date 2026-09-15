//! Execution loop that turns an [`Agent`] into a chain.
use std::{collections::HashMap, sync::Arc};

use async_trait::async_trait;
use serde_json::json;
use tokio::sync::Mutex;

use langchainx_chain::{ChainError, chain_trait::Chain};
use langchainx_core::{
    language_models::GenerateResult,
    schemas::{
        LogTools,
        agent::{AgentAction, AgentEvent},
        memory::BaseMemory,
        messages::Message,
    },
    tools::Tool,
};
use langchainx_memory::SimpleMemory;
use langchainx_prompt::prompt::PromptArgs;

use crate::agent::Agent;
use crate::error::AgentError;

// TODO(#102): Add governance and audit middleware around planning and tool execution.
/// Repeatedly plans and executes tool actions until the agent finishes or reaches its limit.
pub struct AgentExecutor<A>
where
    A: Agent,
{
    agent: A,
    max_iterations: Option<i32>,
    break_if_error: bool,
    /// Optional conversation memory loaded before planning and updated on completion.
    pub memory: Option<Arc<Mutex<dyn BaseMemory>>>,
}

impl<A> AgentExecutor<A>
where
    A: Agent,
{
    /// Creates an executor with a ten-action threshold, no memory, and recoverable tool errors.
    ///
    /// The threshold is checked after each planned action batch executes.
    pub fn from_agent(agent: A) -> Self {
        Self {
            agent,
            max_iterations: Some(10),
            break_if_error: false,
            memory: None,
        }
    }

    /// Sets the action-count threshold checked after each planned batch executes.
    pub fn with_max_iterations(mut self, max_iterations: i32) -> Self {
        self.max_iterations = Some(max_iterations);
        self
    }

    /// Uses the supplied conversation memory for agent inputs and completed turns.
    pub fn with_memory(mut self, memory: Arc<Mutex<dyn BaseMemory>>) -> Self {
        self.memory = Some(memory);
        self
    }

    /// Controls whether a tool error aborts execution instead of becoming an observation.
    pub fn with_break_if_error(mut self, break_if_error: bool) -> Self {
        self.break_if_error = break_if_error;
        self
    }

    fn get_name_to_tools(&self) -> HashMap<String, Arc<dyn Tool>> {
        let mut name_to_tool = HashMap::new();
        for tool in self.agent.get_tools().iter() {
            log::debug!("Loading Tool:{}", tool.name());
            name_to_tool.insert(tool.name().trim().replace(" ", "_"), tool.clone());
        }
        name_to_tool
    }
}

// TODO(#103): Stream planning, tool-call, observation, failure, and completion events.
#[async_trait]
impl<A> Chain for AgentExecutor<A>
where
    A: Agent + Send + Sync,
{
    async fn call(&self, input_variables: PromptArgs) -> Result<GenerateResult, ChainError> {
        self.validate_input(&input_variables)?;
        let mut input_variables = input_variables.clone();
        let name_to_tools = self.get_name_to_tools();
        let mut steps: Vec<(AgentAction, String)> = Vec::new();
        log::debug!("steps: {:?}", steps);
        if let Some(memory) = &self.memory {
            let memory = memory.lock().await;
            input_variables.insert("chat_history".to_string(), json!(memory.messages()));
        } else {
            input_variables.insert(
                "chat_history".to_string(),
                json!(SimpleMemory::new().messages()),
            );
        }

        loop {
            let agent_event = self
                .agent
                .plan(&steps, input_variables.clone())
                .await
                .map_err(|e| ChainError::AgentError(format!("Error in agent planning: {}", e)))?;
            match agent_event {
                AgentEvent::Action(actions) => {
                    for action in actions {
                        log::debug!("Action: {:?}", action.tool_input);
                        let tool = name_to_tools
                            .get(&action.tool.trim().replace(" ", "_"))
                            .ok_or_else(|| {
                                AgentError::ToolError(format!("Tool {} not found", action.tool))
                            })
                            .map_err(|e| ChainError::AgentError(e.to_string()))?;

                        let observation_result = tool.call(&action.tool_input).await;

                        let observation = match observation_result {
                            Ok(result) => result,
                            Err(err) => {
                                log::info!("The tool return the following error: {}", err);
                                if self.break_if_error {
                                    return Err(ChainError::AgentError(
                                        AgentError::ToolError(err.to_string()).to_string(),
                                    ));
                                } else {
                                    format!("The tool return the following error: {}", err)
                                }
                            }
                        };

                        steps.push((action, observation));
                    }
                }
                AgentEvent::Finish(finish) => {
                    if let Some(memory) = &self.memory {
                        let mut memory = memory.lock().await;

                        let input = input_variables.get("input").ok_or_else(|| {
                            ChainError::MissingInputVariable {
                                key: "input".to_string(),
                                expected: self.required_keys(),
                                provided: input_variables.keys().cloned().collect(),
                            }
                        })?;
                        memory.add_user_message(match input {
                            serde_json::Value::String(s) => s,
                            x => x,
                        });

                        let mut tools_ai_message_seen: HashMap<String, ()> = HashMap::default();
                        for (action, observation) in steps {
                            let LogTools { tool_id, tools } = serde_json::from_str(&action.log)?;
                            let tools_value: serde_json::Value = serde_json::from_str(&tools)?;
                            if tools_ai_message_seen.insert(tools, ()).is_none() {
                                memory.add_message(
                                    Message::new_ai_message("").with_tool_calls(tools_value),
                                );
                            }
                            memory.add_message(Message::new_tool_message(observation, tool_id));
                        }

                        memory.add_ai_message(&finish.output);
                    }
                    return Ok(GenerateResult {
                        generation: finish.output,
                        ..Default::default()
                    });
                }
            }

            if let Some(max_iterations) = self.max_iterations
                && steps.len() >= max_iterations as usize
            {
                return Ok(GenerateResult {
                    generation: "Max iterations reached".to_string(),
                    ..Default::default()
                });
            }
        }
    }

    async fn invoke(&self, input_variables: PromptArgs) -> Result<String, ChainError> {
        let result = self.call(input_variables).await?;
        Ok(result.generation)
    }

    fn required_keys(&self) -> Vec<String> {
        vec!["input".to_string()]
    }

    fn get_input_keys(&self) -> Vec<String> {
        self.required_keys()
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use async_trait::async_trait;
    use serde_json::Value;

    use super::*;
    use langchainx_chain::Chain;
    use langchainx_core::{
        schemas::agent::{AgentAction, AgentEvent, AgentFinish},
        tools::ToolError,
    };
    use langchainx_prompt::prompt_args;

    use crate::agent::Agent;

    struct FakeAgent {
        events: Arc<Mutex<Vec<AgentEvent>>>,
        tools: Vec<Arc<dyn Tool>>,
    }

    impl FakeAgent {
        fn new(events: Vec<AgentEvent>) -> Self {
            Self {
                events: Arc::new(Mutex::new(events)),
                tools: vec![],
            }
        }

        fn with_tools(mut self, tools: Vec<Arc<dyn Tool>>) -> Self {
            self.tools = tools;
            self
        }
    }

    #[async_trait]
    impl Agent for FakeAgent {
        async fn plan(
            &self,
            _steps: &[(AgentAction, String)],
            _inputs: PromptArgs,
        ) -> Result<AgentEvent, AgentError> {
            let mut events = self.events.lock().await;
            if events.is_empty() {
                Ok(AgentEvent::Finish(AgentFinish {
                    output: "done".into(),
                }))
            } else {
                Ok(events.remove(0))
            }
        }

        fn get_tools(&self) -> Vec<Arc<dyn Tool>> {
            self.tools.clone()
        }
    }

    struct FakeTool {
        name: String,
        response: String,
    }

    impl FakeTool {
        fn new(name: &str, response: &str) -> Arc<Self> {
            Arc::new(Self {
                name: name.into(),
                response: response.into(),
            })
        }
    }

    #[async_trait]
    impl Tool for FakeTool {
        fn name(&self) -> String {
            self.name.clone()
        }
        fn description(&self) -> String {
            "fake tool".into()
        }
        async fn run(&self, _input: Value) -> Result<String, ToolError> {
            Ok(self.response.clone())
        }
    }

    #[tokio::test]
    async fn executor_finish_on_first_plan() {
        let agent = FakeAgent::new(vec![AgentEvent::Finish(AgentFinish {
            output: "42".into(),
        })]);
        let executor = AgentExecutor::from_agent(agent);
        let result = executor
            .invoke(prompt_args! { "input" => "what is 6x7" })
            .await
            .expect("executor failed");
        assert_eq!(result, "42");
    }

    #[tokio::test]
    async fn executor_rejects_missing_input() {
        let agent = FakeAgent::new(vec![AgentEvent::Finish(AgentFinish {
            output: "should not run".into(),
        })]);
        let executor = AgentExecutor::from_agent(agent);

        let result = executor.invoke(PromptArgs::new()).await;

        assert!(matches!(
            result,
            Err(ChainError::MissingInputVariable { ref key, .. }) if key == "input"
        ));
    }

    #[tokio::test]
    async fn executor_calls_tool_then_finishes() {
        let tool = FakeTool::new("calculator", "result_of_tool");
        let agent = FakeAgent::new(vec![
            AgentEvent::Action(vec![AgentAction {
                tool: "calculator".into(),
                tool_input: "2+2".into(),
                log: "".into(),
            }]),
            AgentEvent::Finish(AgentFinish {
                output: "used tool".into(),
            }),
        ])
        .with_tools(vec![tool]);

        let executor = AgentExecutor::from_agent(agent);
        let result = executor
            .invoke(prompt_args! { "input" => "calculate" })
            .await
            .expect("executor failed");
        assert_eq!(result, "used tool");
    }

    #[tokio::test]
    async fn executor_unknown_tool_returns_error() {
        let agent = FakeAgent::new(vec![AgentEvent::Action(vec![AgentAction {
            tool: "nonexistent".into(),
            tool_input: "x".into(),
            log: "".into(),
        }])]);
        let executor = AgentExecutor::from_agent(agent);
        let result = executor.invoke(prompt_args! { "input" => "go" }).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn executor_respects_max_iterations() {
        let tool = FakeTool::new("loop_tool", "observation");
        let events: Vec<AgentEvent> = (0..10)
            .map(|_| {
                AgentEvent::Action(vec![AgentAction {
                    tool: "loop_tool".into(),
                    tool_input: "x".into(),
                    log: "".into(),
                }])
            })
            .collect();
        let agent = FakeAgent::new(events).with_tools(vec![tool]);

        let executor = AgentExecutor::from_agent(agent).with_max_iterations(2);
        let result = executor
            .invoke(prompt_args! { "input" => "loop" })
            .await
            .expect("executor failed");
        assert_eq!(result, "Max iterations reached");
    }
}
