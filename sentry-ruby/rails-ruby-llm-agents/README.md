# Rails + RubyLLM + sentry-agents reproduction

A standard Rails app with a persisted, multi-turn `RubyLLM::Agent` chat. It makes real OpenRouter requests and sends the resulting Sentry traces using the local `sentry-agents` checkout at `../../../sentry-ruby/sentry-agents`.

## Requirements

- Ruby 3.2 or newer
- `SENTRY_DSN` for Sentry event delivery (optional when only checking the local response)
- `OPENROUTER_API_KEY_WORK` for the real model request

## Run

From this directory:

```bash
bundle install
bundle exec rails db:migrate
SENTRY_DSN="https://..." OPENROUTER_API_KEY_WORK="..." bundle exec rails server
```

Open [http://localhost:3000](http://localhost:3000). Enter a prompt and submit it. The form keeps the persisted Rails `chat_id` in a hidden field, so each follow-up continues the same conversation. Use **New chat** to start a separate conversation.

Prompts that exercise the tools and history:

1. `What time is it in UTC? Use the current_time tool.`
2. `Add 19 and 23 using the calculator tool.`
3. `What have I asked you so far?`

The `CurrentTimeTool` uses the local system clock. `CalculatorTool` performs the addition directly in Ruby; neither tool is stubbed.

The app uses the `openai/gpt-6-luna` model through OpenRouter. RubyLLM supplies each persisted chat's database ID to the agent instrumentation; the app never sets a conversation ID manually.

With a Sentry DSN, the conversation should produce a `gen_ai.invoke_agent` transaction containing child `gen_ai.chat` and `gen_ai.execute_tool` spans from `sentry-agents`. The agent and its child spans should carry the Rails chat ID as `gen_ai.conversation.id` across turns.

The Sentry initializer enables GenAI input and output collection so traces contain prompts and model responses. Do not use a production DSN with sensitive prompts.

## Environment

- Ruby 4.0.5
- Rails 8.1.4.1
- RubyLLM 2.2.3
- sentry-ruby and sentry-rails from `../../../sentry-ruby`
- sentry-agents 7.3.0 from `../../../sentry-ruby`
