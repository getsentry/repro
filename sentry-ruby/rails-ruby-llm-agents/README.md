# Rails + RubyLLM + sentry-agents reproduction

A standard Rails app that makes a real OpenRouter request through a `RubyLLM::Agent` and sends the resulting Sentry trace using the local `sentry-agents` checkout at `../../../sentry-ruby/sentry-agents`.

## Requirements

- Ruby 3.2 or newer
- `SENTRY_DSN` for Sentry event delivery (optional when only checking the local response)
- `OPENROUTER_API_KEY` for the real model request

## Run

From this directory:

```bash
bundle install
SENTRY_DSN="https://..." OPENROUTER_API_KEY="..." bundle exec rails server
```

In another terminal, make a real request:

```bash
curl "http://localhost:3000/chat?conversation_id=conv_123&prompt=What%20is%20the%20capital%20of%20France%3F"
```

The app uses the `openai/gpt-6-luna` model through OpenRouter. The response is returned as plain text. With a Sentry DSN, the request should produce a `gen_ai.invoke_agent` transaction containing a child `gen_ai.chat` span from `sentry-agents`; both should carry `gen_ai.conversation.id=conv_123`.

The Sentry initializer enables GenAI input and output collection so the trace contains the prompt and model response. Do not use a production DSN with sensitive prompts.

## Environment

- Ruby 4.0.5
- Rails 8.1.4.1
- RubyLLM 2.2.3
- sentry-ruby and sentry-rails from `../../../sentry-ruby`
- sentry-agents 7.3.0 from `../../../sentry-ruby`
