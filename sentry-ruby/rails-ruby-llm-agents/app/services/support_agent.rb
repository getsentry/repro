class SupportAgent < RubyLLM::Agent
  model "openai/gpt-6-luna", provider: :openrouter, assume_model_exists: true
  instructions "Answer clearly in one or two sentences."
end
