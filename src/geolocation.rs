use alloc::string::String;
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use embassy_time::{Duration, Timer, with_timeout};
use esp_println::println;

use crate::network::{HttpClient, HttpTransport};

const GEOLOCATION_ENDPOINT: &str = "http://ip-api.com/json/?fields=status,message,lat,lon,offset";

#[derive(Debug, serde::Deserialize)]
struct GeolocationPayload {
    status: String,
    message: Option<String>,
    lat: Option<f64>,
    lon: Option<f64>,
    offset: Option<i32>,
}

#[derive(Clone, Copy)]
pub struct Geolocation {
    pub latitude: f64,
    pub longitude: f64,
    /// Seconds east of UTC, including the service's current daylight-saving offset.
    pub timezone_offset: i32,
}

pub static LOCATION: Signal<CriticalSectionRawMutex, Geolocation> = Signal::new();

#[derive(Debug)]
enum Error {
    RequestFailed(reqwless::Error),
    ResponseReadFailed(reqwless::Error),
    ResponseParseFailed(serde_json::Error),
    HttpStatus(u16),
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::RequestFailed(error) => write!(f, "request failed: {error:?}"),
            Self::ResponseReadFailed(error) => write!(f, "response read failed: {error:?}"),
            Self::ResponseParseFailed(error) => write!(f, "invalid JSON: {error}"),
            Self::HttpStatus(status) => write!(f, "HTTP status {status}"),
        }
    }
}

async fn get_geolocation_request(client: &mut HttpClient<'_>) -> Result<GeolocationPayload, Error> {
    let mut request = client
        .request(reqwless::request::Method::GET, GEOLOCATION_ENDPOINT)
        .await
        .map_err(Error::RequestFailed)?;

    let mut buffer = [0; 1024];
    let response = request
        .send(&mut buffer)
        .await
        .map_err(Error::RequestFailed)?;

    if !response.status.is_successful() {
        return Err(Error::HttpStatus(response.status.0));
    }

    let body = response
        .body()
        .read_to_end()
        .await
        .map_err(Error::ResponseReadFailed)?;

    serde_json::from_slice(body).map_err(Error::ResponseParseFailed)
}

/// Locate the requesting public IP; no separate IP lookup or TLS client is required.
pub async fn get_geolocation(client: &mut HttpClient<'_>) -> Option<Geolocation> {
    match get_geolocation_request(client).await {
        Ok(geolocation_response) => {
            if geolocation_response.status != "success" {
                println!(
                    "Geolocation service failed: {:?}",
                    geolocation_response.message
                );
                return None;
            }
            let (Some(lon), Some(lat), Some(offset)) = (
                geolocation_response.lon,
                geolocation_response.lat,
                geolocation_response.offset,
            ) else {
                println!(
                    "Incomplete geolocation response: {:?}",
                    geolocation_response
                );
                return None;
            };
            if !(-180.0..=180.0).contains(&lon)
                || !(-90.0..=90.0).contains(&lat)
                || !(-86_400..=86_400).contains(&offset)
            {
                println!("Invalid geolocation response: {:?}", geolocation_response);
                return None;
            }
            Some(Geolocation {
                latitude: lat,
                longitude: lon,
                timezone_offset: offset,
            })
        }

        Err(e) => {
            println!("Failed to get geolocation: {e}");
            None
        }
    }
}

#[embassy_executor::task]
pub async fn locate(transport: HttpTransport) {
    loop {
        transport.wait_ready().await;
        let mut client = transport.client();
        match with_timeout(Duration::from_secs(20), get_geolocation(&mut client)).await {
            Ok(Some(location)) => {
                println!(
                    "Geolocation updated; UTC offset {} seconds.",
                    location.timezone_offset
                );
                LOCATION.signal(location);
                Timer::after_secs(3600).await;
            }
            result => {
                if result.is_err() {
                    println!("Geolocation request timed out.");
                }
                println!("Geolocation unavailable; retrying in 60 seconds.");
                Timer::after_secs(60).await;
            }
        }
    }
}
