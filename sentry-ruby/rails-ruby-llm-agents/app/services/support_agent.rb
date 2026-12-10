class SupportAgent < RubyLLM::Agent
  chat_class Chat
  model "openai/gpt-6-luna", provider: :openrouter, assume_model_exists: true
  instructions "Use current_time for current time questions and calculator for addition. Answer clearly in one or two sentences."
  tools CurrentTimeTool, CalculatorTool
end
