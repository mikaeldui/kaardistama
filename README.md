# kaardistama

A Rust client for the Estonian Land and Spatial Development Board's
[In-AKS address gazetteer](https://maaruum.ee/sites/default/files/documents/2026-06/in_aadress_developer_manual.pdf).
It uses the JSON service and a blocking HTTP client.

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
coordinates. The service uses x for easting (six digits) and y for northing
(seven digits). Optional `Search` fields expose supported filters; the service
limits `results` to 100 and ignores it for coordinate searches. The service's
own error code is returned in `Response::error`; network, HTTP and JSON errors
are returned as `reqwest::Error`. Unknown response fields are retained in
`other`. The default endpoint can be replaced using `Client::with_endpoint`.

This client covers the JSON gazetteer, not the browser map/editor component or
the XML service. Since it uses blocking I/O, call it outside an async runtime or
from a dedicated blocking thread.

CI checks formatting, Clippy, tests and documentation on pushes and pull
requests. Successful pushes to the default branch publish to crates.io using
`CARGO_REGISTRY_TOKEN`, with version `0.<run number>.<run attempt>`.
