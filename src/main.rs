use anyhow::Result;
use mailwoman_client::{
    libpostal, mailwoman, nominatim, photon,
    mailwoman::types::{
        BatchRequest, BatchResponseResultsItem, GeocodeRequest, ParseRequest,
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
        PhotonResponse::PhotonFeatureCollection(fc) => {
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
    println!("\n=== Local Mailwoman /v1 API ===");

    match client
        .parse_post(&ParseRequest {
            address: sample.to_string(),
            debug: None,
        })
        .await
    {
        Ok(res) => {
            let outcome = res.into_inner();
            println!(
                "  /v1/parse -> {} solution(s) for {:?}",
                outcome.solutions.len(),
                outcome.input.body
            );
        }
        Err(err) => {
            eprintln!(
                "  /v1/parse failed ({err}). Start the local container with `docker compose up -d`."
            );
            return;
        }
    }

    match client
        .geocode(&GeocodeRequest {
            address: sample.to_string(),
        })
        .await
    {
        Ok(res) => {
            let outcome = res.into_inner();
            println!(
                "  /v1/geocode -> tier={:?}, coords=({:?}, {:?}), locality={:?}",
                outcome.resolution_tier, outcome.lat, outcome.lon, outcome.locality
            );
        }
        Err(err) => {
            println!("  /v1/geocode -> {err} (mount gazetteer data under ./mailwoman-data)");
        }
    }

    match client
        .batch(&BatchRequest {
            addresses: vec![
                sample.to_string(),
                "10 Downing Street, London SW1A 2AA, UK".to_string(),
            ],
        })
        .await
    {
        Ok(res) => {
            let batch = res.into_inner();
            println!("  /v1/batch -> {} result(s):", batch.results.len());
            for item in batch.results {
                match item {
                    BatchResponseResultsItem::GeocodeOutcome(outcome) => {
                        println!(
                            "    {:?} -> tier={:?}, coords=({:?}, {:?})",
                            outcome.input, outcome.resolution_tier, outcome.lat, outcome.lon
                        );
                    }
                    BatchResponseResultsItem::Object { input, error } => {
                        println!("    {input:?} -> error={error}");
                    }
                }
            }
        }
        Err(err) => {
            println!("  /v1/batch -> {err} (mount gazetteer data under ./mailwoman-data)");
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
