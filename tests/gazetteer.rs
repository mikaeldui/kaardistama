use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
};

use kaardistama::{
    Apartments, ApiError, Client, ClientError, Criterion, Feature, History, KohuType, Search,
};

fn server(status: &str, body: &str) -> (Client, thread::JoinHandle<String>) {
    let (endpoint, handle) = server_endpoint(status, body);
    (Client::with_endpoint(endpoint), handle)
}

fn server_endpoint(status: &str, body: &str) -> (reqwest::Url, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let endpoint = format!("http://{}/gazetteer", listener.local_addr().unwrap());
    let response = format!(
        "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    let handle = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut bytes = [0; 8192];
        let n = stream.read(&mut bytes).unwrap();
        stream.write_all(response.as_bytes()).unwrap();
        String::from_utf8(bytes[..n].to_vec()).unwrap()
    });
    (endpoint.parse().unwrap(), handle)
}

#[tokio::test]
async fn searches_with_encoded_options_and_deserializes_results() {
    let (client, handle) = server(
        "200 OK",
        r#"{"addresses":[{"pikkaadress":"Mustamäe tee 51","liikVal":"EHITISHOONE","adr_id":"2105921","sihtnumber":"10621","appartments":[{"tahis":"1","ads_oid":"MR1"}],"newField":42}],"externalResults":[]}"#,
    );
    let mut search = Search::address("Mustamäe tee 51 & 52")
        .features([Feature::Building, Feature::CadastralUnit]);
    search.apartments = Some(Apartments::Include);
    search.geometry = Some(true);
    search.history = Some(History::Since(2000));
    search.results = Some(20);
    let response = client.search(&search).await.unwrap();
    let request = handle.join().unwrap();
    let target = request
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap();
    let url = reqwest::Url::parse(&format!("http://localhost{target}")).unwrap();
    let params: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
    assert_eq!(params["address"], "Mustamäe tee 51 & 52");
    assert_eq!(params["features"], "EHITISHOONE,KATASTRIYKSUS");
    assert_eq!(params["appartment"], "1");
    assert_eq!(params["geometry"], "1");
    assert_eq!(params["ihist"], "2000");
    assert_eq!(params["results"], "20");
    assert_eq!(response.addresses[0].sihtnumber.as_deref(), Some("10621"));
    assert_eq!(
        response.addresses[0].appartments[0].tahis.as_deref(),
        Some("1")
    );
    assert_eq!(response.addresses[0].other["newField"], 42);
    assert!(response.other.contains_key("externalResults"));
}

#[tokio::test]
async fn coordinates_and_service_errors_are_preserved() {
    let (client, handle) = server("200 OK", r#"{"error":"EIEESTI"}"#);
    let mut search = Search::new(Criterion::Coordinates {
        x: 539621.34,
        y: 6587208.36,
    });
    search.nearest = Some(true);
    search.radius = Some(100);
    let error = client.search(&search).await.unwrap_err();
    let request = handle.join().unwrap();
    assert!(request.contains("x=539621.34"));
    assert!(request.contains("y=6587208.36"));
    assert!(request.contains("nearest=1"));
    assert!(request.contains("radius=100"));
    assert!(matches!(
        error,
        ClientError::Api(ApiError::CoordinatesOutsideEstonia)
    ));
}

#[tokio::test]
async fn propagates_http_errors() {
    let (client, handle) = server("500 Internal Server Error", "{}");
    assert!(matches!(
        client.search(&Search::address("Tallinn")).await,
        Err(ClientError::HttpStatus { status, body })
            if status.as_u16() == 500 && body == "{}"
    ));
    handle.join().unwrap();
}

#[tokio::test]
async fn parses_documented_codes_from_http_error_bodies() {
    let (client, handle) = server("500 Internal Server Error", r#"{"error":"LYHITXT"}"#);
    let error = client.search(&Search::address("x")).await.unwrap_err();
    assert!(matches!(error, ClientError::Api(ApiError::TooShortText)));
    handle.join().unwrap();
}

#[tokio::test]
async fn preserves_unknown_codes_and_service_messages() {
    let (client, handle) = server("200 OK", r#"{"error":"NEW_ERROR_2"}"#);
    assert!(matches!(
        client.search(&Search::address("Tallinn")).await,
        Err(ClientError::Api(ApiError::UnknownCode(code))) if code == "NEW_ERROR_2"
    ));
    handle.join().unwrap();

    let (client, handle) = server("200 OK", r#"{"error":"Search failed; please retry"}"#);
    assert!(matches!(
        client.search(&Search::address("Tallinn")).await,
        Err(ClientError::Api(ApiError::Message(message))) if message == "Search failed; please retry"
    ));
    handle.join().unwrap();
}

#[tokio::test]
async fn maps_all_documented_api_error_codes() {
    let cases = [
        ("LYHITXT", ApiError::TooShortText),
        ("LYHITXT2", ApiError::TooShortAfterFiltering),
        ("LYHITXT3", ApiError::TooShortAfterFailedSearch),
        ("EIEESTI", ApiError::CoordinatesOutsideEstonia),
        ("LIIGAYLDINE", ApiError::QueryTooGeneral),
        ("EIEHAK", ApiError::InvalidEhak),
        ("LYHIIn-AKSOID", ApiError::TooShortObjectId),
        ("PIKKIn-AKSOID", ApiError::TooLongObjectId),
        ("LYHITUNNUS", ApiError::TooShortRegistryId),
        ("LYHIADRID", ApiError::TooShortAddressId),
        ("LYHIADOBID", ApiError::TooShortObjectVersionId),
        ("LYHIKYTUNNUS", ApiError::TooShortCadastralId),
        ("EILIIK", ApiError::InvalidObjectType),
        ("DBERROR", ApiError::Database),
        ("error_500", ApiError::Database),
    ];
    for (wire, expected) in cases {
        let body = format!(r#"{{"error":"{wire}"}}"#);
        let (client, handle) = server("200 OK", &body);
        let error = client
            .search(&Search::address("Tallinn"))
            .await
            .unwrap_err();
        assert!(matches!(error, ClientError::Api(actual) if actual == expected));
        handle.join().unwrap();
    }
}

#[tokio::test]
async fn object_identifiers_are_comma_separated() {
    let (client, handle) = server("200 OK", r#"{"addresses":[]}"#);
    client
        .search(&Search::new(Criterion::ObjectIds(vec![
            "ME1".into(),
            "CU2".into(),
        ])))
        .await
        .unwrap();
    let request = handle.join().unwrap();
    assert!(request.contains("adsoid=ME1%2CCU2"));
}

#[tokio::test]
async fn serializes_documented_kohu_filters_and_object_version() {
    let (client, handle) = server(
        "200 OK",
        r#"{"pois":[{"avalik_nimi":"Maaamet","tyyp":"10"}],"knrs":[{"knr_id":"42","kuju":"POINT(1 2)"}]}"#,
    );
    let mut search = Search::object_version("8723966");
    search.kohu_types = vec![KohuType::Type10, KohuType::Type16];
    search.local_regions_only = Some(true);
    search.match_diacritics = Some(false);
    search.coordinates = Some((540568.0, 6589383.0));
    let response = client.search(&search).await.unwrap();
    let request = handle.join().unwrap();
    let target = request
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap();
    let url = reqwest::Url::parse(&format!("http://localhost{target}")).unwrap();
    let params: std::collections::HashMap<_, _> = url.query_pairs().into_owned().collect();
    assert_eq!(params["address"], "##8723966");
    assert_eq!(params["type"], "10,16");
    assert_eq!(params["maPiirkond"], "1");
    assert_eq!(params["iTappAsendus"], "0");
    assert_eq!(params["x"], "540568");
    assert_eq!(params["y"], "6589383");
    assert_eq!(response.pois[0].avalik_nimi.as_deref(), Some("Maaamet"));
    assert_eq!(response.knrs[0].knr_id.as_deref(), Some("42"));
}

#[tokio::test]
async fn xml_service_returns_raw_xml_and_uses_same_parameters() {
    let (xml_url, handle) = server_endpoint("200 OK", "<addresses/>");
    // Both endpoints can be configured independently.
    let endpoint: reqwest::Url = "https://example.com/gazetteer".parse().unwrap();
    let client = Client::with_endpoints(endpoint, xml_url);
    let result = client
        .search_xml(&Search::new(Criterion::AddressId("2105345".into())))
        .await
        .unwrap();
    assert_eq!(result, "<addresses/>");
    assert!(handle.join().unwrap().contains("adrid=2105345"));
}

#[tokio::test]
async fn jsonp_sends_encoded_callback_and_returns_body() {
    let (client, handle) = server("200 OK", r#"result({"addresses":[]})"#);
    assert_eq!(
        client
            .search_jsonp(&Search::address("Tallinn"), "result")
            .await
            .unwrap(),
        r#"result({"addresses":[]})"#
    );
    assert!(handle.join().unwrap().contains("callback=result"));
}

#[tokio::test]
async fn jsonp_api_error_is_typed() {
    let (client, handle) = server(
        "500 Internal Server Error",
        r#"testCallback({"error":"EIEHAK"})"#,
    );
    assert!(matches!(
        client
            .search_jsonp(&Search::address("Tallinn"), "testCallback")
            .await,
        Err(ClientError::Api(ApiError::InvalidEhak))
    ));
    handle.join().unwrap();
}
