# kaardistama

A Rust client for the Estonian Land and Spatial Development Board's
[In-AKS address gazetteer](In-AKS%20arendusjuhend.md).
It uses a blocking HTTP client.

```toml
[dependencies]
kaardistama = "0"
```

## Development

Open the repository in a VS Code Dev Container to get a Rust toolchain with
Rust Analyzer, Clippy and rustfmt. Run the test suite with `cargo test`.

```rust,no_run
use kaardistama::{Apartments, Client, Feature, Search};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut search = Search::address("Mustamäe tee 51")
        .features([Feature::Building, Feature::CadastralUnit]);
    search.apartments = Some(Apartments::Include);
    search.results = Some(20);

    let response = Client::new().search(&search)?;
    if let Some(error) = &response.error {
        eprintln!("Gazetteer error: {error}");
    }
    for address in response.addresses {
        println!("{:?}: {:?}", address.pikkaadress, address.sihtnumber);
    }
    Ok(())
}
```

`Criterion` also supports address IDs, object IDs, building IDs and L-EST97
coordinates. Use `Search::object_version` for ADOB_ID, and `Search::address`
for a registry or cadastral identifier. Coordinates may also be combined with
another search criterion using `Search::coordinates`. The service uses x for easting (six digits) and y for northing
(seven digits). Optional `Search` fields expose supported filters; the service
limits `results` to 100 and ignores it for coordinate searches. The service's
own errors are returned as `ClientError::Api(ApiError::...)`, including when the
service sends the error in a non-success HTTP response. Documented error codes
have dedicated `ApiError` variants; unrecognized codes and free-form messages
are preserved as `UnknownCode` and `Message`. Other non-success HTTP responses,
transport failures and invalid JSON have separate `ClientError` variants.
Unknown response fields are retained in `other`. The documented `ky` flag is
exposed as `unregistered_parcels` and includes pending cadastral units.

`Client::search` returns typed JSON results. `Client::search_xml` returns the XML
service response as text, and `Client::search_jsonp` returns the JSONP response
without executing it. `Client::with_endpoint` overrides the JSON endpoint;
`Client::with_endpoints` overrides both JSON and XML endpoints.

The guide also describes JavaScript map and editor component functions. Those
are browser UI APIs, not HTTP endpoints, and are not implemented by this Rust
client. In particular, the guide does not specify the underlying HTTP contract
for the widget's bbox and geometry searches. Since this client uses blocking
I/O, call it outside an async runtime or from a dedicated blocking thread.

CI checks formatting, Clippy, tests and documentation on pushes and pull
requests. Successful pushes to the default branch publish to crates.io using
`CARGO_REGISTRY_TOKEN`, with version `0.<run number>.<run attempt>`.
