mod common;

/// Deterministic: /health always returns 200.
#[tokio::test]
async fn health_ok() {
    let (base, _h) = common::spawn_app().await;
    let res = reqwest::get(format!("{base}/health")).await.unwrap();
    assert!(res.status().is_success());
}

/// Deterministic: 404 returns structured error.
#[tokio::test]
async fn not_found_is_structured_error() {
    let (base, _h) = common::spawn_app().await;
    let res = reqwest::get(format!("{base}/nonexistent")).await.unwrap();
    assert_eq!(res.status(), 404);
    let body: serde_json::Value = res.json().await.unwrap();
    assert_eq!(body["code"], "NOT_FOUND");
}

/// Route and validation contract, without accessing DexScreener.
#[tokio::test]
async fn pumpfun_routes_are_mounted_once_and_validate_inputs() {
    let (base, _h) = common::spawn_app().await;
    let client = reqwest::Client::new();
    for path in [
        "/pumpfun/trending", "/pumpfun/market-summary", "/pumpfun/search",
        "/pumpfun/token/example", "/pumpfun/bonding-curve/example",
        "/pumpfun/new-tokens", "/pumpfun/top-gainers", "/pumpfun/top-losers",
    ] {
        // A non-GET method proves the route exists without invoking its handler.
        let res = client.post(format!("{base}{path}")).send().await.unwrap();
        assert_eq!(res.status(), 405, "expected 405 for {path}");
    }
    for path in [
        "/pumpfun/search", "/pumpfun/search?query=%20",
        "/pumpfun/trending?limit=0", "/pumpfun/market-summary?limit=101",
        "/pumpfun/new-tokens?limit=18446744073709551615",
        "/pumpfun/top-gainers?limit=101", "/pumpfun/top-losers?limit=101",
        "/pumpfun/token/invalid", "/pumpfun/bonding-curve/invalid",
    ] {
        let res = client.get(format!("{base}{path}")).send().await.unwrap();
        assert_eq!(res.status(), 400, "expected 400 for {path}");
        let body: serde_json::Value = res.json().await.unwrap();
        assert_eq!(body["code"], "BAD_REQUEST");
    }
    let res = client.get(format!("{base}/pumpfun/pumpfun/trending")).send().await.unwrap();
    assert_eq!(res.status(), 404, "duplicated route prefix must not be mounted");
}

#[tokio::test]
#[ignore] // live upstreams
async fn data_endpoints_live() {
    let (base, _h) = common::spawn_app().await;
    for path in [
        "/news", "/forex?limit=2", "/crypto?limit=2", "/future?limit=2",
        "/insider?limit=2", "/group?limit=2", "/reddit/stocks?limit=2",
        "/trending/stocks?limit=2",
    ] {
        let res = reqwest::get(format!("{base}{path}")).await.unwrap();
        assert!(res.status().is_success(), "failed: {path}");
    }
}

#[tokio::test]
#[ignore] // live upstreams
async fn yahoo_endpoints_live() {
    let (base, _h) = common::spawn_app().await;
    let res = reqwest::get(format!("{base}/metrics/yahoo?symbols=AAPL&range=1mo&interval=1d")).await.unwrap();
    assert!(res.status().is_success());
    let res = reqwest::get(format!("{base}/rank/yahoo?symbols=AAPL,MSFT&range=1mo&interval=1d")).await.unwrap();
    assert!(res.status().is_success());
}

#[tokio::test]
#[ignore] // live upstreams
async fn finviz_endpoints_live() {
    let (base, _h) = common::spawn_app().await;
    let res = reqwest::get(format!("{base}/screener/candidates?signal=TopGainers&order=Price&screener=Performance&limit=5")).await.unwrap();
    assert!(res.status().is_success());
}

#[tokio::test]
#[ignore] // live upstreams
async fn options_endpoint_live() {
    let (base, _h) = common::spawn_app().await;
    let res = reqwest::get(format!("{base}/options/recommendations?symbols=AAPL&side=call&min_dte=7&max_dte=30&range=1mo&interval=1d&limit=5")).await.unwrap();
    assert!(res.status().is_success());
}

#[tokio::test]
#[ignore] // live upstreams
async fn kraken_endpoints_live() {
    let (base, _h) = common::spawn_app().await;
    for path in ["/kraken/status", "/kraken/time", "/kraken/ticker", "/kraken/assets", "/kraken/pairs"] {
        let res = reqwest::get(format!("{base}{path}")).await.unwrap();
        assert!(res.status().is_success(), "failed: {path} status {}", res.status());
    }
}

#[tokio::test]
#[ignore] // live upstreams
async fn coingecko_endpoints_live() {
    let (base, _h) = common::spawn_app().await;
    let res = reqwest::get(format!("{base}/coingecko/top?limit=3")).await.unwrap();
    let json: serde_json::Value = res.json().await.unwrap();
    assert!(json.get("success").is_some());
    assert!(json.get("data").is_some());
}
