class ChatController < ApplicationController
  def show
    @chat = SupportAgent.find(params[:chat_id]) if params[:chat_id].present?
    @messages = @chat ? @chat.messages.where.not(role: "system") : []
  end

  def create
    prompt = params.require(:prompt).strip
    return redirect_to root_path(chat_id: params[:chat_id]) if prompt.empty?

    @chat = if params[:chat_id].present?
      SupportAgent.find(params[:chat_id])
    else
      SupportAgent.create!
    end
    @chat.ask(prompt)

    redirect_to root_path(chat_id: @chat.id)
  end
end
