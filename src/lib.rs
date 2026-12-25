//! An async client for the Estonian In-AKS address gazetteer.
//!
//! ```
//! use kaardistama::{Client, Feature, Search};
//!
//! # async fn example() -> Result<(), Box<dyn std::error::Error>> {
//! let search = Search::address("Mustamäe tee 51")
//!     .features([Feature::Building, Feature::CadastralUnit]);
//! let response = Client::new().search(&search).await?;
//! for address in response.addresses {
//!     println!("{}", address.pikkaadress.as_deref().unwrap_or(""));
//! }
//! # Ok(())
//! # }
//! ```

use std::{collections::BTreeMap, error::Error as StdError, fmt};

use serde::Deserialize;
use serde_json::Value;

/// The public JSON gazetteer endpoint.
pub const GAZETTEER_URL: &str = "https://aks.geoportaal.ee/inaks/inaadress/gazetteer";

/// The public XML gazetteer endpoint.
pub const XML_SERVICE_URL: &str = "https://aks.geoportaal.ee/inaks/inaadress/service";

/// Address object types supported by object-based searches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Feature {
    AdministrativeUnit,
    SmallPlace,
    CadastralUnit,
    Street,
    Building,
}

impl Feature {
    fn as_str(self) -> &'static str {
        match self {
            Self::AdministrativeUnit => "EHAK",
            Self::SmallPlace => "VAIKEKOHT",
            Self::CadastralUnit => "KATASTRIYKSUS",
            Self::Street => "TANAV",
            Self::Building => "EHITISHOONE",
        }
    }
}

/// How the service searches for apartments.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Apartments {
    Exclude,
    Include,
    WithoutBuilding,
}

impl Apartments {
    fn as_str(self) -> &'static str {
        match self {
            Self::Exclude => "0",
            Self::Include => "1",
            Self::WithoutBuilding => "2",
        }
    }
}

/// Historical address lookup. Omitting this filter uses the service default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum History {
    Exclude,
    Since(u16),
}

/// KOHU object type codes accepted by the POI and KNR filters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KohuType {
    Type10,
    Type11,
    Type12,
    Type13,
    Type14,
    Type15,
    Type16,
}

impl KohuType {
    fn as_str(self) -> &'static str {
        match self {
            Self::Type10 => "10",
            Self::Type11 => "11",
            Self::Type12 => "12",
            Self::Type13 => "13",
            Self::Type14 => "14",
            Self::Type15 => "15",
            Self::Type16 => "16",
        }
    }
}

/// An error reported by the In-AKS gazetteer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiError {
    TooShortText,
    TooShortAfterFiltering,
    TooShortAfterFailedSearch,
    CoordinatesOutsideEstonia,
    QueryTooGeneral,
    InvalidEhak,
    TooShortObjectId,
    TooLongObjectId,
    TooShortRegistryId,
    TooShortAddressId,
    TooShortObjectVersionId,
    TooShortCadastralId,
    InvalidObjectType,
    Database,
    /// A service error message that is not one of the documented codes.
    Message(String),
    /// An error code not yet known to this client.
    UnknownCode(String),
}

impl ApiError {
    fn from_service_value(value: &str) -> Self {
        match value {
            "LYHITXT" => Self::TooShortText,
            "LYHITXT2" => Self::TooShortAfterFiltering,
            "LYHITXT3" => Self::TooShortAfterFailedSearch,
            "EIEESTI" => Self::CoordinatesOutsideEstonia,
            "LIIGAYLDINE" => Self::QueryTooGeneral,
            "EIEHAK" => Self::InvalidEhak,
            "LYHIIn-AKSOID" | "LYHIADSOID" => Self::TooShortObjectId,
            "PIKKIn-AKSOID" | "PIKKADSOID" => Self::TooLongObjectId,
            "LYHITUNNUS" => Self::TooShortRegistryId,
            "LYHIADRID" => Self::TooShortAddressId,
            "LYHIADOBID" => Self::TooShortObjectVersionId,
            "LYHIKYTUNNUS" => Self::TooShortCadastralId,
            "EILIIK" => Self::InvalidObjectType,
            "DBERROR" | "error_500" => Self::Database,
            value
                if value
                    .chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_') =>
            {
                Self::UnknownCode(value.to_owned())
            }
            value => Self::Message(value.to_owned()),
        }
    }

    /// Returns the documented code for this error variant, or its original
    /// value when the service sent an unknown code or free-form message.
    pub fn as_str(&self) -> &str {
        match self {
            Self::TooShortText => "LYHITXT",
            Self::TooShortAfterFiltering => "LYHITXT2",
            Self::TooShortAfterFailedSearch => "LYHITXT3",
            Self::CoordinatesOutsideEstonia => "EIEESTI",
            Self::QueryTooGeneral => "LIIGAYLDINE",
            Self::InvalidEhak => "EIEHAK",
            Self::TooShortObjectId => "LYHIIn-AKSOID",
            Self::TooLongObjectId => "PIKKIn-AKSOID",
            Self::TooShortRegistryId => "LYHITUNNUS",
            Self::TooShortAddressId => "LYHIADRID",
            Self::TooShortObjectVersionId => "LYHIADOBID",
            Self::TooShortCadastralId => "LYHIKYTUNNUS",
            Self::InvalidObjectType => "EILIIK",
            Self::Database => "DBERROR",
            Self::Message(message) | Self::UnknownCode(message) => message,
        }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl StdError for ApiError {}

impl<'de> Deserialize<'de> for ApiError {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let value = String::deserialize(deserializer)?;
        Ok(Self::from_service_value(&value))
    }
}

/// Failure while making or decoding a gazetteer request.
#[derive(Debug)]
pub enum ClientError {
    Api(ApiError),
    HttpStatus {
        status: reqwest::StatusCode,
        body: String,
    },
    Transport(reqwest::Error),
    Decode(serde_json::Error),
}

impl fmt::Display for ClientError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api(error) => write!(f, "In-AKS API error: {error}"),
            Self::HttpStatus { status, body } => {
                write!(f, "In-AKS returned HTTP {status}: {body}")
            }
            Self::Transport(error) => write!(f, "In-AKS request failed: {error}"),
            Self::Decode(error) => write!(f, "invalid In-AKS JSON response: {error}"),
        }
    }
}

impl StdError for ClientError {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::Transport(error) => Some(error),
            Self::Decode(error) => Some(error),
            Self::Api(error) => Some(error),
            Self::HttpStatus { .. } => None,
        }
    }
}

/// Search criterion. Coordinates are the service's L-EST97 x (easting,
/// six digits) and y (northing, seven digits), not latitude and longitude.
#[derive(Debug, Clone, PartialEq)]
pub enum Criterion {
    Address(String),
    AddressId(String),
    ObjectIds(Vec<String>),
    BuildingId(String),
    Coordinates { x: f64, y: f64 },
}

/// A gazetteer query with optional filters.
#[derive(Debug, Clone, PartialEq)]
pub struct Search {
    pub criterion: Criterion,
    pub features: Vec<Feature>,
    pub apartments: Option<Apartments>,
    pub results: Option<u8>,
    pub ehak: Option<String>,
    pub geometry: Option<bool>,
    pub unique: Option<bool>,
    pub nearest: Option<bool>,
    pub radius: Option<u32>,
    pub history: Option<History>,
    pub assistants: Option<bool>,
    pub points_of_interest: Option<bool>,
    pub place_names: Option<bool>,
    pub related_objects: Option<bool>,
    pub register_relations: Option<bool>,
    pub building_data: Option<bool>,
    pub apartment_data: Option<bool>,
    pub technical_addresses: Option<bool>,
    /// Include pending cadastral units (`ky`); the field name is retained for compatibility.
    pub unregistered_parcels: Option<bool>,
    /// KOHU type codes applied to both POI and KNR searches.
    pub kohu_types: Vec<KohuType>,
    /// Limit KNR results to settlements, quarters, small islands and sub-municipalities.
    pub local_regions_only: Option<bool>,
    /// Match words containing diacritics.
    pub match_diacritics: Option<bool>,
    /// Coordinates may also accompany another criterion. A coordinate criterion
    /// takes precedence over this field.
    pub coordinates: Option<(f64, f64)>,
}

impl Search {
    pub fn new(criterion: Criterion) -> Self {
        Self {
            criterion,
            features: Vec::new(),
            apartments: None,
            results: None,
            ehak: None,
            geometry: None,
            unique: None,
            nearest: None,
            radius: None,
            history: None,
            assistants: None,
            points_of_interest: None,
            place_names: None,
            related_objects: None,
            register_relations: None,
            building_data: None,
            apartment_data: None,
            technical_addresses: None,
            unregistered_parcels: None,
            kohu_types: Vec::new(),
            local_regions_only: None,
            match_diacritics: None,
            coordinates: None,
        }
    }

    pub fn address(address: impl Into<String>) -> Self {
        Self::new(Criterion::Address(address.into()))
    }

    /// Search for an address object version using the documented `##` prefix.
    pub fn object_version(id: impl AsRef<str>) -> Self {
        Self::address(format!("##{}", id.as_ref()))
    }

    pub fn features(mut self, features: impl IntoIterator<Item = Feature>) -> Self {
        self.features = features.into_iter().collect();
        self
    }

    fn parameters(&self) -> Vec<(&'static str, String)> {
        let mut params = Vec::new();
        match &self.criterion {
            Criterion::Address(value) => params.push(("address", value.clone())),
            Criterion::AddressId(value) => params.push(("adrid", value.clone())),
            Criterion::ObjectIds(values) => params.push(("adsoid", values.join(","))),
            Criterion::BuildingId(value) => params.push(("hooneoid", value.clone())),
            Criterion::Coordinates { x, y } => {
                params.push(("x", x.to_string()));
                params.push(("y", y.to_string()));
            }
        }
        if !matches!(self.criterion, Criterion::Coordinates { .. })
            && let Some((x, y)) = self.coordinates
        {
            params.push(("x", x.to_string()));
            params.push(("y", y.to_string()));
        }
        if !self.features.is_empty() {
            params.push((
                "features",
                self.features
                    .iter()
                    .map(|f| f.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
            ));
        }
        if let Some(value) = self.apartments {
            params.push(("appartment", value.as_str().into()));
        }
        if let Some(value) = self.results {
            params.push(("results", value.to_string()));
        }
        if let Some(value) = &self.ehak {
            params.push(("ehak", value.clone()));
        }
        for (name, value) in [
            ("geometry", self.geometry),
            ("unik", self.unique),
            ("nearest", self.nearest),
            ("help", self.assistants),
            ("poi", self.points_of_interest),
            ("knr", self.place_names),
            ("seos", self.related_objects),
            ("seosreg", self.register_relations),
            ("ehr1", self.building_data),
            ("ehr2", self.apartment_data),
            ("tech", self.technical_addresses),
            ("ky", self.unregistered_parcels),
            ("maPiirkond", self.local_regions_only),
            ("iTappAsendus", self.match_diacritics),
        ] {
            if let Some(value) = value {
                params.push((name, if value { "1" } else { "0" }.into()));
            }
        }
        if !self.kohu_types.is_empty() {
            params.push((
                "type",
                self.kohu_types
                    .iter()
                    .map(|value| value.as_str())
                    .collect::<Vec<_>>()
                    .join(","),
            ));
        }
        if let Some(value) = self.radius {
            params.push(("radius", value.to_string()));
        }
        if let Some(value) = self.history {
            params.push((
                "ihist",
                match value {
                    History::Exclude => "0".into(),
                    History::Since(year) => year.to_string(),
                },
            ));
        }
        params
    }
}

/// A reusable asynchronous HTTP client. Use [`Client::with_endpoint`] for an
/// alternate gazetteer endpoint or a test server.
#[derive(Debug, Clone)]
pub struct Client {
    http: reqwest::Client,
    endpoint: reqwest::Url,
    xml_endpoint: reqwest::Url,
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}

impl Client {
    pub fn new() -> Self {
        Self {
            http: reqwest::Client::new(),
            endpoint: GAZETTEER_URL.parse().expect("valid gazetteer URL"),
            xml_endpoint: XML_SERVICE_URL.parse().expect("valid XML service URL"),
        }
    }

    pub fn with_endpoint(endpoint: reqwest::Url) -> Self {
        Self {
            endpoint,
            ..Self::new()
        }
    }

    /// Set separate JSON and XML endpoints, for example when using a proxy.
    pub fn with_endpoints(endpoint: reqwest::Url, xml_endpoint: reqwest::Url) -> Self {
        Self {
            endpoint,
            xml_endpoint,
            ..Self::new()
        }
    }

    /// Performs a search. Documented service error codes are returned as
    /// [`ClientError::Api`], including when the service uses a non-success HTTP
    /// status. Other HTTP, transport, and JSON errors have distinct variants.
    pub async fn search(&self, search: &Search) -> Result<Response, ClientError> {
        let body = self.get_text(self.endpoint.clone(), search, None).await?;
        parse_response(&body)
    }

    /// Query the XML service with the same search parameters. Returns the
    /// complete XML document; the guide does not specify a complete XML schema.
    pub async fn search_xml(&self, search: &Search) -> Result<String, ClientError> {
        self.get_text(self.xml_endpoint.clone(), search, None).await
    }

    /// Request JSONP. The returned JavaScript is not evaluated by this library.
    pub async fn search_jsonp(
        &self,
        search: &Search,
        callback: &str,
    ) -> Result<String, ClientError> {
        self.get_text(self.endpoint.clone(), search, Some(callback))
            .await
    }

    async fn get_text(
        &self,
        endpoint: reqwest::Url,
        search: &Search,
        callback: Option<&str>,
    ) -> Result<String, ClientError> {
        let mut request = self.http.get(endpoint).query(&search.parameters());
        if let Some(callback) = callback {
            request = request.query(&[("callback", callback)]);
        }
        let response = request.send().await.map_err(ClientError::Transport)?;
        let status = response.status();
        let body = response.text().await.map_err(ClientError::Transport)?;
        check_body(status, body, callback.is_some())
    }
}

fn parse_response(body: &str) -> Result<Response, ClientError> {
    let mut response: Response = serde_json::from_str(body).map_err(ClientError::Decode)?;
    if let Some(error) = response.error.take() {
        return Err(ClientError::Api(error));
    }
    Ok(response)
}

fn check_body(
    status: reqwest::StatusCode,
    body: String,
    jsonp: bool,
) -> Result<String, ClientError> {
    if status.is_success() {
        if jsonp && let Some(error) = parse_api_error(&body) {
            return Err(ClientError::Api(error));
        }
        return Ok(body);
    }
    if let Some(error) = parse_api_error(&body) {
        return Err(ClientError::Api(error));
    }
    Err(ClientError::HttpStatus { status, body })
}

fn parse_api_error(body: &str) -> Option<ApiError> {
    let body = body.trim();
    let json = if body.starts_with('{') {
        body
    } else {
        let (_, json) = body.split_once('(')?;
        json.strip_suffix(')')?.trim()
    };
    serde_json::from_str::<ErrorBody>(json)
        .ok()
        .map(|body| body.error)
}

/// JSON gazetteer response. Unknown fields are retained for forward compatibility.
#[derive(Debug, Clone, Deserialize)]
pub struct Response {
    #[serde(default)]
    pub addresses: Vec<Address>,
    #[serde(default)]
    pub appartments: Vec<Apartment>,
    pub error: Option<ApiError>,
    pub host: Option<String>,
    #[serde(default)]
    pub pois: Vec<Poi>,
    #[serde(default)]
    pub knrs: Vec<PlaceName>,
    #[serde(flatten)]
    pub other: BTreeMap<String, Value>,
}

#[derive(Deserialize)]
struct ErrorBody {
    error: ApiError,
}

/// A point-of-interest search result.
#[derive(Debug, Clone, Deserialize)]
pub struct Poi {
    pub avalik_nimi: Option<String>,
    pub avalik_alias: Option<String>,
    pub tyyp: Option<String>,
    pub tyyp_nimi: Option<String>,
    pub andmeallikas: Option<String>,
    #[serde(flatten)]
    pub other: BTreeMap<String, Value>,
}

/// A place-name register search result.
#[derive(Debug, Clone, Deserialize)]
pub struct PlaceName {
    pub knr_id: Option<String>,
    pub avalik_nimi: Option<String>,
    pub tyyp_nimi: Option<String>,
    pub kuju: Option<String>,
    #[serde(flatten)]
    pub other: BTreeMap<String, Value>,
}

/// Address fields use the names and string representations returned by In-AKS.
#[derive(Debug, Clone, Deserialize)]
pub struct Address {
    pub pikkaadress: Option<String>,
    pub taisaadress: Option<String>,
    pub ipikkaadress: Option<String>,
    pub aadresstekst: Option<String>,
    #[serde(rename = "liikVal")]
    pub liik_val: Option<String>,
    pub tunnus: Option<String>,
    pub ads_oid: Option<String>,
    pub adr_id: Option<String>,
    pub adob_id: Option<String>,
    pub maakond: Option<String>,
    pub omavalitsus: Option<String>,
    pub asustusyksus: Option<String>,
    pub liikluspind: Option<String>,
    pub aadress_nr: Option<String>,
    pub kort_nr: Option<String>,
    pub sihtnumber: Option<String>,
    pub viitepunkt_x: Option<String>,
    pub viitepunkt_y: Option<String>,
    pub viitepunkt_l: Option<String>,
    pub viitepunkt_b: Option<String>,
    pub kvaliteet: Option<String>,
    pub kaugus: Option<String>,
    pub olek: Option<String>,
    pub koodaadress: Option<String>,
    pub asum: Option<String>,
    pub ehak: Option<String>,
    pub ehakmk: Option<String>,
    pub ehakov: Option<String>,
    pub boundingbox: Option<String>,
    pub g_boundingbox: Option<String>,
    #[serde(default)]
    pub poid: Vec<String>,
    #[serde(default)]
    pub appartments: Vec<Apartment>,
    #[serde(flatten)]
    pub other: BTreeMap<String, Value>,
}

/// An apartment associated with an address.
#[derive(Debug, Clone, Deserialize)]
pub struct Apartment {
    pub tahis: Option<String>,
    pub ads_oid: Option<String>,
    pub adr_id: Option<String>,
    pub adob_id: Option<String>,
    pub koodaadress: Option<String>,
    #[serde(flatten)]
    pub other: BTreeMap<String, Value>,
}
