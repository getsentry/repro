Sentry.init do |config|
  config.dsn = ENV["SENTRY_DSN"]
  config.traces_sample_rate = 1.0
  config.data_collection.gen_ai.inputs = true
  config.data_collection.gen_ai.outputs = true
end
