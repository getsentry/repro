class CalculatorTool < RubyLLM::Tool
  description "Adds two numbers."
  parameter :left, type: "number", description: "The first number"
  parameter :right, type: "number", description: "The second number"

  def execute(left:, right:)
    { result: left.to_f + right.to_f }
  end
end
