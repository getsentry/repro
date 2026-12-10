Rails.application.routes.draw do
  root "chat#show"
  get "up" => "rails/health#show", as: :rails_health_check
  get "chat", to: "chat#show"
  post "chat", to: "chat#create"
end
