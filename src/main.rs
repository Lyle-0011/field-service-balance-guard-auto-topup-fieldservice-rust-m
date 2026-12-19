use field_service_balance_guard::{protect_work_order, DispatchStatus, FollowUp, InfraiClient, WorkOrder};

#[tokio::main]
async fn main() {
    let order = WorkOrder { id: "WO-1042".into(), technician: "Mina".into(), photo_count: 3, dispatch: DispatchStatus::Assigned, follow_up: FollowUp::Scheduled };
    let client = InfraiClient::from_env().expect("INFRAI_API_KEY is required");
    let recipient = std::env::var("INFRAI_EMAIL_TO").expect("INFRAI_EMAIL_TO is required");
    client.execute(client.balance().await.expect("build balance request")).await.expect("balance request failed");
    let decision = protect_work_order(&client, &order, 18.40, &recipient).await.expect("work-order request failed");
    println!("{}: {} photos, balance ${:.2}, recharge={}", order.id, order.photo_count, decision.balance_usd, decision.recharge_configured);
}
