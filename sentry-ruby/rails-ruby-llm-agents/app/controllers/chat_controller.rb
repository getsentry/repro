class ChatController < ApplicationController
  def show
    Sentry.set_conversation_id(params[:conversation_id]) if params[:conversation_id].present?

    prompt = params.fetch(:prompt, "Say hello in one short sentence.")
    render plain: SupportAgent.new.ask(prompt).content
  end
end
