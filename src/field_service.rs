use std::env;
use serde_json::json;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServiceError {
    MissingApiKey,
    Infrai(String),
    Transport(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WorkOrder {
    pub id: String,
    pub technician: String,
    pub photo_count: u32,
    pub dispatch: DispatchStatus,
    pub follow_up: FollowUp,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DispatchStatus { Queued, Assigned, Complete }

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FollowUp { Pending, Scheduled, Closed }

#[derive(Debug, Clone, PartialEq)]
pub struct BalanceDecision {
    pub balance_usd: f64,
    pub recharge_configured: bool,
}

#[derive(Debug, Clone)]
pub struct Request { pub method: &'static str, pub path: String, pub authorization: String, pub body: Option<String> }

pub struct InfraiClient { key: String, base_url: String }

impl InfraiClient {
    pub fn from_env() -> Result<Self, ServiceError> {
        let key = env::var("INFRAI_API_KEY").map_err(|_| ServiceError::MissingApiKey)?;
        Ok(Self { key, base_url: "https://api.infrai.cc".to_string() })
    }

    fn request(&self, method: &'static str, path: &str, body: Option<String>) -> Request {
        Request { method, path: format!("{}{}", self.base_url, path), authorization: format!("Bearer {}", self.key), body }
    }

    pub async fn execute(&self, request: Request) -> Result<String, ServiceError> {
        let client = reqwest::Client::new();
        let builder = match request.method {
            "GET" => client.get(&request.path),
            "PUT" => client.put(&request.path),
            "POST" => client.post(&request.path),
            method => return Err(ServiceError::Transport(format!("unsupported method: {}", method))),
        }.header("Authorization", &request.authorization).header("Content-Type", "application/json");
        let response = builder.body(request.body.unwrap_or_default()).send().await
            .map_err(|error| ServiceError::Transport(error.to_string()))?;
        let status = response.status().as_u16();
        let body = response.text().await.map_err(|error| ServiceError::Transport(error.to_string()))?;
        self.decode_envelope(status, &body).map(|_| body)
    }

    pub async fn balance(&self) -> Result<Request, ServiceError> {
        Ok(self.request("GET", "/v1/account/balance", None))
    }

    pub async fn configure_autorecharge(&self, trigger_balance: f64, recharge_amount: f64) -> Result<Request, ServiceError> {
        let body = json!({"trigger_balance": trigger_balance, "recharge_amount": recharge_amount}).to_string();
        Ok(self.request("PUT", "/v1/account/autorecharge/configure", Some(body)))
    }

    pub async fn send_follow_up(&self, to: &str, subject: &str, body: &str) -> Result<Request, ServiceError> {
        let payload = json!({"to": to, "subject": subject, "body": body}).to_string();
        Ok(self.request("POST", "/v1/email/send", Some(payload)))
    }

    pub fn decode_envelope(&self, status: u16, json: &str) -> Result<(), ServiceError> {
        if json.contains("\"ok\":true") { return Ok(()); }
        if let Some(start) = json.find("\"code\":\"") {
            let rest = &json[start + 8..];
            let code = rest.split('"').next().unwrap_or("unknown");
            return Err(ServiceError::Infrai(format!("{}: {}", status, code)));
        }
        Err(ServiceError::Infrai(format!("{}: envelope rejected", status)))
    }
}

pub fn decide(balance_usd: f64, trigger_balance: f64) -> BalanceDecision {
    BalanceDecision { balance_usd, recharge_configured: balance_usd <= trigger_balance }
}

pub async fn protect_work_order(client: &InfraiClient, order: &WorkOrder, balance_usd: f64, recipient: &str) -> Result<BalanceDecision, ServiceError> {
    let decision = decide(balance_usd, 20.0);
    if decision.recharge_configured { client.execute(client.configure_autorecharge(20.0, 100.0).await?).await?; }
    if matches!(order.follow_up, FollowUp::Scheduled) { client.execute(client.send_follow_up(recipient, "Work-order follow-up", &format!("Order {} is assigned to {}", order.id, order.technician)).await?).await?; }
    Ok(decision)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn low_balance_requests_recharge() {
        assert!(decide(19.99, 20.0).recharge_configured);
        assert!(!decide(20.01, 20.0).recharge_configured);
    }
}
