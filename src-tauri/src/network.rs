use crate::models::{EndpointProbe, NetworkProbe};
use crate::process::PolicySummary;
use std::time::{Duration, Instant};

pub fn mask_ip(ip: &str) -> String {
    let trimmed = ip.trim();
    if trimmed.contains('.') {
        let parts: Vec<&str> = trimmed.split('.').collect();
        if parts.len() == 4 {
            return format!("{}.{}.*.*", parts[0], parts[1]);
        }
    }
    if trimmed.contains(':') {
        let parts: Vec<&str> = trimmed.split(':').collect();
        if parts.len() >= 2 {
            return format!("{}:{}:*:*", parts[0], parts[1]);
        }
    }
    "***".to_string()
}

async fn probe_endpoint(client: &reqwest::Client, name: &str, url: &str) -> EndpointProbe {
    let started = Instant::now();
    match client.get(url).send().await {
        Ok(resp) => EndpointProbe {
            name: name.to_string(),
            url: url.to_string(),
            reachable: true,
            status_code: Some(resp.status().as_u16()),
            latency_ms: Some(started.elapsed().as_millis() as u64),
        },
        Err(_) => EndpointProbe {
            name: name.to_string(),
            url: url.to_string(),
            reachable: false,
            status_code: None,
            latency_ms: None,
        },
    }
}

async fn probe_cloudflare_trace(client: &reqwest::Client) -> (Option<String>, Option<String>) {
    let Ok(resp) = client
        .get("https://www.cloudflare.com/cdn-cgi/trace")
        .send()
        .await
    else {
        return (None, None);
    };
    let Ok(body) = resp.text().await else {
        return (None, None);
    };

    let mut loc = None;
    let mut ip = None;
    for line in body.lines() {
        if let Some(val) = line.strip_prefix("loc=") {
            loc = Some(val.trim().to_ascii_uppercase());
        } else if let Some(val) = line.strip_prefix("ip=") {
            ip = Some(mask_ip(val));
        }
    }
    (loc, ip)
}

async fn probe_variations_endpoint(client: &reqwest::Client) -> (EndpointProbe, Option<String>) {
    let url = "https://clientservices.googleapis.com/chrome-variations/seed?osname=win";
    let started = Instant::now();
    match client.head(url).send().await {
        Ok(resp) => {
            let x_country = resp
                .headers()
                .get("x-country")
                .and_then(|v| v.to_str().ok())
                .map(|s| s.trim().to_ascii_uppercase())
                .filter(|s| !s.is_empty());
            (
                EndpointProbe {
                    name: "Chrome Variations".to_string(),
                    url: url.to_string(),
                    reachable: true,
                    status_code: Some(resp.status().as_u16()),
                    latency_ms: Some(started.elapsed().as_millis() as u64),
                },
                x_country,
            )
        }
        Err(_) => (
            EndpointProbe {
                name: "Chrome Variations".to_string(),
                url: url.to_string(),
                reachable: false,
                status_code: None,
                latency_ms: None,
            },
            None,
        ),
    }
}

pub async fn run_network_probe(policy: &PolicySummary) -> NetworkProbe {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(5))
        .user_agent("GlicDoctor/0.1")
        .build()
        .unwrap_or_else(|_| reqwest::Client::new());

    let (trace, p1, (p2, variations_x_country), p3, p4) = tokio::join!(
        probe_cloudflare_trace(&client),
        probe_endpoint(&client, "Gemini Web", "https://gemini.google.com"),
        probe_variations_endpoint(&client),
        probe_endpoint(&client, "Google Accounts", "https://accounts.google.com"),
        probe_endpoint(&client, "Google Policies", "https://policies.google.com/terms"),
    );

    NetworkProbe {
        exit_country: trace.0,
        exit_ip_masked: trace.1,
        variations_x_country,
        proxy_enabled: policy.proxy_enabled,
        proxy_server: policy.proxy_server.clone(),
        tun_detected: policy.tun_detected,
        tun_adapter_name: policy.tun_adapter_name.clone(),
        endpoints: vec![p1, p2, p3, p4],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masks_ipv4_and_ipv6() {
        assert_eq!(mask_ip("104.28.14.99"), "104.28.*.*");
        assert_eq!(mask_ip("2606:4700:10::1"), "2606:4700:*:*");
    }
}
