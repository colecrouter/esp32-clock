use embassy_net::{
    IpEndpoint, Stack,
    dns::DnsQueryType,
    udp::{PacketMetadata, UdpSocket},
};
use embassy_sync::{blocking_mutex::raw::CriticalSectionRawMutex, signal::Signal};
use embassy_time::{Duration, Timer, with_timeout};
use esp_hal::time::Instant;
use esp_println::println;

use crate::network::random_u64;

const NTP_SERVER: &str = "pool.ntp.org";
const NTP_PORT: u16 = 123;
const NTP_EPOCH_OFFSET: u32 = 2_208_988_800;

/// The latest sample pairs a UTC Unix timestamp in milliseconds with its monotonic receive time.
pub static SYNCED_TIME: Signal<CriticalSectionRawMutex, (u64, Instant)> = Signal::new();

#[embassy_executor::task]
pub async fn synchronize(stack: Stack<'static>) {
    loop {
        // Wait for DHCP before resolving the server. The timeout covers DNS and the NTP exchange.
        stack.wait_config_up().await;
        let sample = with_timeout(Duration::from_secs(10), request_time(stack)).await;
        if let Ok(Some((utc_millis, received_at))) = sample {
            SYNCED_TIME.signal((utc_millis, received_at));
            let minute = utc_millis / 60_000 % 1440;
            println!(
                "NTP synchronized at {:02}:{:02} UTC.",
                minute / 60,
                minute % 60
            );
            Timer::after_secs(3600).await;
        } else {
            println!("NTP sync failed. Retrying in 60 seconds.");
            Timer::after_secs(60).await;
        }
    }
}

async fn request_time(stack: Stack<'_>) -> Option<(u64, Instant)> {
    let addresses = stack.dns_query(NTP_SERVER, DnsQueryType::A).await.ok()?;
    let endpoint = IpEndpoint::new(*addresses.first()?, NTP_PORT);
    let (mut rx_meta, mut tx_meta) = ([PacketMetadata::EMPTY; 2], [PacketMetadata::EMPTY; 1]);
    let (mut rx_buffer, mut tx_buffer) = ([0; 512], [0; 48]);
    let mut socket = UdpSocket::new(
        stack,
        &mut rx_meta,
        &mut rx_buffer,
        &mut tx_meta,
        &mut tx_buffer,
    );
    socket.bind(0).ok()?; // Let the stack choose a local UDP port.

    let mut request = [0; 48];
    request[0] = 0x23; // NTP version 4, client mode.
    // The server echoes the transmit field in its originate field so we can match the reply.
    let token = random_u64().to_be_bytes();
    request[40..48].copy_from_slice(&token);
    let sent = Instant::now();
    socket.send_to(&request, endpoint).await.ok()?;

    let mut reply = [0; 512];
    loop {
        let (length, source) = socket.recv_from(&mut reply).await.ok()?;
        let received = Instant::now();
        if source.endpoint == endpoint
            && let Some(utc_millis) =
                decode_time(&reply[..length], token, (received - sent).as_micros())
        {
            return Some((utc_millis, received));
        }
    }
}

fn decode_time(reply: &[u8], token: [u8; 8], round_trip_micros: u64) -> Option<u64> {
    if reply.len() < 48
        || reply[0] >> 6 == 3 // Server clock is unsynchronized.
        || reply[0] & 7 != 4 // Server mode.
        || !(1..=15).contains(&reply[1])
        || reply[24..32] != token
        || reply[32..40] == [0; 8]
        || reply[40..48] == [0; 8]
    {
        return None;
    }
    let server_received = u64::from_be_bytes(reply[32..40].try_into().ok()?);
    let server_sent = u64::from_be_bytes(reply[40..48].try_into().ok()?);
    // Remove the time spent on the server, then estimate the reply's share of the network trip.
    let processing_micros = ntp_micros(server_sent.wrapping_sub(server_received));
    let reply_delay_micros = round_trip_micros.saturating_sub(processing_micros) / 2;

    // Wrapping subtraction keeps dates after the 2036 NTP rollover in the Unix range.
    let unix_time = server_sent.wrapping_sub(u64::from(NTP_EPOCH_OFFSET) << 32);
    if unix_time >> 32 < 1_577_836_800 {
        // Reject timestamps before 2020-01-01 UTC.
        return None;
    }
    let received_millis = (ntp_micros(unix_time) + reply_delay_micros) / 1_000;
    Some(received_millis)
}

fn ntp_micros(fixed_point: u64) -> u64 {
    // NTP timestamps and their differences use 32 whole-second bits and 32 fractional bits.
    let seconds = fixed_point >> 32;
    let fraction = u64::from(fixed_point as u32);
    seconds * 1_000_000 + ((fraction * 1_000_000) >> 32)
}
