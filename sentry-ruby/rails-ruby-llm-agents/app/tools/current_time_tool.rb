require "time"

class CurrentTimeTool < RubyLLM::Tool
  description "Returns the current time in UTC."

  def execute
    { utc_time: Time.now.utc.iso8601 }
  end
end
