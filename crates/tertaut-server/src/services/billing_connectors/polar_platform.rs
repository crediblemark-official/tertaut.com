use reqwest::Client;
use serde_json::{Value, json};

use crate::error::AppError;

pub fn polar_plan_spec(plan_tier: &str) -> Option<(i64, &'static str, &'static str)> {
    match plan_tier {
        "starter" => Some((
            900,
            "Tertaut Starter ($9/mo)",
            "Tertaut Starter plan: up to 1,000 active activations and 3 products.",
        )),
        "indie_pro" => Some((
            2_900,
            "Tertaut Indie / Pro ($29/mo)",
            "Tertaut Indie/Pro plan: up to 2,500 active activations, unlimited products, 0% MoR fee.",
        )),
        "scale" => Some((
            9_900,
            "Tertaut Scale ($99/mo)",
            "Tertaut Scale plan: up to 15,000 active activations, custom domain, reseller portal.",
        )),
        "enterprise" => Some((
            39_900,
            "Tertaut Enterprise ($399/mo)",
            "Tertaut Enterprise plan: SAML SSO, SCIM directory, self-hosted & dedicated SLA.",
        )),
        _ => None,
    }
}

pub async fn ensure_polar_product(
    http: &Client,
    api_base: &str,
    token: &str,
    plan_tier: &str,
) -> Result<(String, i64, &'static str), AppError> {
    let (price_cents, name, description) = polar_plan_spec(plan_tier)
        .ok_or_else(|| AppError::BadRequest(format!("unsupported Polar plan tier: {plan_tier}")))?;

    let list_url = format!("{}/products/?limit=50", api_base.trim_end_matches('/'));
    let list_resp = http
        .get(&list_url)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Polar list products failed: {e}")))?;

    if !list_resp.status().is_success() {
        let status = list_resp.status();
        let text = list_resp.text().await.unwrap_or_default();
        return Err(AppError::BadRequest(format!(
            "Polar API error {status}: {text}"
        )));
    }

    let list_json: Value = list_resp
        .json()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Polar products JSON: {e}")))?;

    if let Some(items) = list_json.get("items").and_then(|v| v.as_array()) {
        for item in items {
            if item.get("is_archived").and_then(|v| v.as_bool()) == Some(true) {
                continue;
            }
            let meta_match =
                item.pointer("/metadata/planTier").and_then(|v| v.as_str()) == Some(plan_tier);
            let name_match = item.get("name").and_then(|v| v.as_str()) == Some(name);
            if (meta_match || name_match)
                && let Some(id) = item.get("id").and_then(|v| v.as_str())
            {
                return Ok((id.to_string(), price_cents, name));
            }
        }
    }

    let create_url = format!("{}/products/", api_base.trim_end_matches('/'));
    let create_resp = http
        .post(&create_url)
        .bearer_auth(token)
        .json(&json!({
            "name": name,
            "description": description,
            "recurring_interval": "month",
            "metadata": { "planTier": plan_tier },
            "prices": [{
                "amount_type": "fixed",
                "price_amount": price_cents,
                "price_currency": "usd"
            }]
        }))
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Polar create product failed: {e}")))?;

    if !create_resp.status().is_success() {
        let status = create_resp.status();
        let text = create_resp.text().await.unwrap_or_default();
        return Err(AppError::BadRequest(format!(
            "Polar create product error {status}: {text}"
        )));
    }

    let created: Value = create_resp
        .json()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Polar product JSON: {e}")))?;
    let id = created
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Polar product response missing id")))?;

    Ok((id.to_string(), price_cents, name))
}

pub struct PolarClient<'a> {
    pub http: &'a Client,
    pub api_base: &'a str,
    pub token: &'a str,
}

pub async fn create_polar_checkout(
    polar: &PolarClient<'_>,
    product_id: &str,
    user_id: &str,
    customer_email: &str,
    plan_tier: &str,
    success_url: &str,
    embed_origin: Option<&str>,
) -> Result<(String, String), AppError> {
    let url = format!("{}/checkouts/", polar.api_base.trim_end_matches('/'));
    let mut payload = json!({
        "products": [product_id],
        "customer_email": customer_email,
        "success_url": success_url,
        "metadata": {
            "userId": user_id,
            "planTier": plan_tier,
        }
    });
    if let Some(origin) = embed_origin.map(str::trim).filter(|s| !s.is_empty()) {
        payload["embed_origin"] = json!(origin);
    }
    let resp = polar
        .http
        .post(&url)
        .bearer_auth(polar.token)
        .json(&payload)
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Polar checkout request failed: {e}")))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(AppError::BadRequest(format!(
            "Polar checkout error {status}: {text}"
        )));
    }

    let body: Value = resp
        .json()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Polar checkout JSON: {e}")))?;
    let checkout_id = body
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Polar checkout missing id")))?
        .to_string();
    let checkout_url = body
        .get("url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Polar checkout missing url")))?
        .to_string();

    Ok((checkout_id, checkout_url))
}

pub async fn get_polar_checkout_paid(
    http: &Client,
    api_base: &str,
    token: &str,
    checkout_id: &str,
) -> Result<bool, AppError> {
    let url = format!(
        "{}/checkouts/{}",
        api_base.trim_end_matches('/'),
        checkout_id.trim()
    );
    let resp = http
        .get(&url)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Polar checkout status failed: {e}")))?;

    if !resp.status().is_success() {
        return Ok(false);
    }

    let body: Value = resp
        .json()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Polar checkout JSON: {e}")))?;
    let status = body.get("status").and_then(|v| v.as_str()).unwrap_or("");
    Ok(matches!(status, "succeeded" | "confirmed"))
}

pub async fn ensure_polar_managed_product(
    http: &Client,
    api_base: &str,
    token: &str,
) -> Result<String, AppError> {
    let list_url = format!("{}/products/?limit=50", api_base.trim_end_matches('/'));
    let list_resp = http
        .get(&list_url)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Polar list products failed: {e}")))?;
    if !list_resp.status().is_success() {
        let status = list_resp.status();
        let text = list_resp.text().await.unwrap_or_default();
        return Err(AppError::BadRequest(format!(
            "Polar API error {status}: {text}"
        )));
    }
    let list_json: Value = list_resp
        .json()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Polar products JSON: {e}")))?;

    if let Some(items) = list_json.get("items").and_then(|v| v.as_array()) {
        for item in items {
            if item.get("is_archived").and_then(|v| v.as_bool()) == Some(true) {
                continue;
            }
            let meta_match = item
                .pointer("/metadata/tertautManaged")
                .and_then(|v| v.as_str())
                == Some("true");
            let name_match =
                item.get("name").and_then(|v| v.as_str()) == Some("Tertaut Managed Checkout");
            if (meta_match || name_match)
                && let Some(id) = item.get("id").and_then(|v| v.as_str())
            {
                return Ok(id.to_string());
            }
        }
    }

    let create_url = format!("{}/products/", api_base.trim_end_matches('/'));
    let create_resp = http
        .post(&create_url)
        .bearer_auth(token)
        .json(&json!({
            "name": "Tertaut Managed Checkout",
            "description": "One-time software license checkout powered by Tertaut.",
            "metadata": { "tertautManaged": "true" },
            "prices": [{
                "amount_type": "custom",
                "price_currency": "usd",
                "minimum_amount": 100
            }]
        }))
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Polar create product failed: {e}")))?;

    if !create_resp.status().is_success() {
        let status = create_resp.status();
        let text = create_resp.text().await.unwrap_or_default();
        return Err(AppError::BadRequest(format!(
            "Polar create product error {status}: {text}"
        )));
    }
    let created: Value = create_resp
        .json()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Polar product JSON: {e}")))?;
    let id = created
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Polar product missing id")))?;
    Ok(id.to_string())
}

pub async fn create_polar_managed_checkout(
    polar: &PolarClient<'_>,
    product_id: &str,
    transaction_id: &str,
    app_id: &str,
    customer_email: &str,
    amount_cents: i64,
    success_url: &str,
) -> Result<(String, String), AppError> {
    let url = format!("{}/checkouts/", polar.api_base.trim_end_matches('/'));
    let resp = polar
        .http
        .post(&url)
        .bearer_auth(polar.token)
        .json(&json!({
            "products": [product_id],
            "amount": amount_cents,
            "customer_email": customer_email,
            "success_url": success_url,
            "metadata": {
                "checkoutTransactionId": transaction_id,
                "appId": app_id,
            }
        }))
        .send()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("Polar checkout request failed: {e}")))?;

    if !resp.status().is_success() {
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        return Err(AppError::BadRequest(format!(
            "Polar checkout error {status}: {text}"
        )));
    }
    let body: Value = resp
        .json()
        .await
        .map_err(|e| AppError::Internal(anyhow::anyhow!("invalid Polar checkout JSON: {e}")))?;
    let checkout_id = body
        .get("id")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Polar checkout missing id")))?
        .to_string();
    let checkout_url = body
        .get("url")
        .and_then(|v| v.as_str())
        .ok_or_else(|| AppError::Internal(anyhow::anyhow!("Polar checkout missing url")))?
        .to_string();
    Ok((checkout_id, checkout_url))
}
