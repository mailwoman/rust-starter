use anyhow::Result;
use mailwoman_client::{
    libpostal, mailwoman, nominatim, photon,
    mailwoman::types::{
        BatchRequest, BatchRequestAddressesItem, GeocodeRequest, GeocodeRequestAddress,
        ParseRequest, ParseRequestAddress, StampedBatchResponseResultsItem,
    },
    photon::types::PhotonResponse,
};

struct Clients {
    photon: photon::Client,
    mailwoman: mailwoman::Client,
    nominatim: nominatim::Client,
    libpostal: libpostal::Client,
}

fn build_clients() -> Clients {
    let mailwoman = match std::env::var("MAILWOMAN_BASE_URL") {
        Ok(url) if !url.is_empty() => mailwoman::Client::new(&url),
        _ => mailwoman_client::mailwoman_local(),
    };

    Clients {
        photon: mailwoman_client::photon_hosted(),
        mailwoman,
        nominatim: mailwoman_client::nominatim_local(),
        libpostal: mailwoman_client::libpostal_local(),
    }
}

async fn run_hosted_photon(client: &photon::Client) -> Result<()> {
    println!(
        "=== Hosted Photon autocomplete ({}) ===",
        mailwoman_client::PHOTON_HOSTED_BASE_URL
    );

    let response = client
        .search(None, None, None, None, Some(3), None, None, Some("berlin"))
        .await?;

    match response.into_inner() {
        PhotonResponse::StampedPhotonFeatureCollection(fc) => {
            for feature in &fc.features {
                let coords = &feature.geometry.coordinates;
                let props = &feature.properties;
                let name = props.name.as_deref().unwrap_or("?");
                let country = props.country.as_deref().unwrap_or("?");
                println!("  {name} [{country}] -> {:.4}, {:.4}", coords[1], coords[0]);
            }
        }
        PhotonResponse::Array(places) => {
            println!("  Received {} JSON-LD place(s)", places.len());
        }
    }

    Ok(())
}

async fn run_local_mailwoman(client: &mailwoman::Client) {
    let sample = "1600 Pennsylvania Ave NW, Washington, DC 20500";
    println!("\n=== Local Mailwoman HTTP API ===");

    let parse_address: ParseRequestAddress = sample.parse().expect("valid address length");
    match client
        .parse_address(&ParseRequest {
            address: parse_address,
            debug: false,
            input_mode: None,
        })
        .await
    {
        Ok(res) => {
            let outcome = res.into_inner();
            println!(
                "  /parse -> {} component(s) for {:?}",
                outcome.components.len(),
                outcome.input
            );
        }
        Err(err) => {
            eprintln!(
                "  /parse failed ({err}). Start the local container with `docker compose up -d`."
            );
            return;
        }
    }

    let geocode_address: GeocodeRequestAddress = sample.parse().expect("valid address length");
    match client
        .geocode_address(&GeocodeRequest {
            access_hint_router: None,
            address: geocode_address,
            allow_osm_standardization: false,
            bias: vec![],
            include_access_hint: false,
            include_positions: false,
            include_standardized: false,
            include_tree: false,
            input_mode: None,
            outcome_filter: vec![],
            outcome_hint: None,
            parent: None,
            position_preference: None,
            postal_standard: None,
            profile: None,
        })
        .await
    {
        Ok(res) => {
            let outcome = res.into_inner();
            println!("  /geocode -> {outcome:?}");
        }
        Err(err) => {
            println!("  /geocode -> {err} (mount gazetteer data under ./mailwoman-data)");
        }
    }

    let batch_addresses: Vec<BatchRequestAddressesItem> = [
        sample,
        "10 Downing Street, London SW1A 2AA, UK",
    ]
    .into_iter()
    .map(|addr| addr.parse().expect("valid address length"))
    .collect();

    match client
        .geocode_batch(&BatchRequest {
            addresses: batch_addresses,
            input_mode: None,
        })
        .await
    {
        Ok(res) => {
            let batch = res.into_inner();
            println!("  /batch -> {} result(s):", batch.results.len());
            for item in batch.results {
                match item {
                    StampedBatchResponseResultsItem::GeocodeResult(outcome) => {
                        println!("    result -> {outcome:?}");
                    }
                    StampedBatchResponseResultsItem::RowError(err) => {
                        println!("    {:?} -> error={}", err.input, err.error);
                    }
                }
            }
        }
        Err(err) => {
            println!("  /batch -> {err} (mount gazetteer data under ./mailwoman-data)");
        }
    }
}

async fn run_local_dropins(nominatim: &nominatim::Client, libpostal: &libpostal::Client) {
    println!("\n=== Local drop-in servers (Nominatim :8080, libpostal :8081) ===");

    match nominatim.status().await {
        Ok(res) => {
            let status = res.into_inner();
            println!("  Nominatim /status -> {} ({})", status.status, status.message);
        }
        Err(err) => println!("  Nominatim /status unavailable: {err}"),
    }

    match libpostal
        .parse_get(Some("1600 Pennsylvania Ave NW, Washington, DC 20500"), None)
        .await
    {
        Ok(res) => {
            let components = res.into_inner();
            println!("  libpostal /parse -> {} component(s)", components.len());
        }
        Err(err) => println!("  libpostal /parse unavailable: {err}"),
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let clients = build_clients();

    run_hosted_photon(&clients.photon).await?;
    run_local_mailwoman(&clients.mailwoman).await;

    if std::env::var("MAILWOMAN_CHECK_DROPINS").as_deref() == Ok("1") {
        run_local_dropins(&clients.nominatim, &clients.libpostal).await;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs_all_four_typed_clients() {
        let clients = build_clients();
        let _ = (&clients.photon, &clients.mailwoman, &clients.nominatim, &clients.libpostal);
    }
}
