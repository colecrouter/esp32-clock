use embassy_executor::Spawner;
use embassy_net::{
    Runner, Stack, StackResources,
    dns::DnsSocket,
    tcp::client::{TcpClient, TcpClientState},
};
use embassy_time::{Duration, Timer};
use esp_hal::{peripherals::WIFI, rng::Rng};
use esp_println::println;
use esp_radio::wifi::{Config, ControllerConfig, Interface, WifiController, sta::StationConfig};
use static_cell::StaticCell;

// DHCP, DNS, NTP, and one shared HTTP connection.
static STACK_RESOURCES: StaticCell<StackResources<4>> = StaticCell::new();
static TCP_STATE: StaticCell<TcpClientState<1, 4096, 4096>> = StaticCell::new();

pub type HttpClient<'a> =
    reqwless::client::HttpClient<'a, TcpClient<'static, 1, 4096, 4096>, DnsSocket<'static>>;

/// HTTP transport for geolocation requests.
pub struct HttpTransport {
    stack: Stack<'static>,
    tcp: TcpClient<'static, 1, 4096, 4096>,
    dns: DnsSocket<'static>,
}

impl HttpTransport {
    /// Wait for DHCP before making requests; call again after reconnecting.
    pub async fn wait_ready(&self) {
        self.stack.wait_config_up().await;
    }

    /// Create a plain HTTP client.
    pub fn client(&self) -> HttpClient<'_> {
        reqwless::client::HttpClient::new(&self.tcp, &self.dns)
    }
}

pub fn start(spawner: Spawner, wifi: WIFI<'static>) -> Option<HttpTransport> {
    // flash-wifi.zsh supplies credentials at build time.
    let (Some(ssid), Some(password)) = (
        option_env!("CLOCK_WIFI_SSID"),
        option_env!("CLOCK_WIFI_PASSWORD"),
    ) else {
        println!("Wi-Fi is unconfigured. Run flash-wifi.zsh to set it up.");
        return None;
    };
    let config = Config::Station(
        StationConfig::default()
            .with_ssid(ssid)
            .with_password(password.into()),
    );
    let Ok((controller, interfaces)) = esp_radio::wifi::new(
        wifi,
        ControllerConfig::default().with_initial_config(config),
    ) else {
        println!("Wi-Fi initialization failed.");
        return None;
    };
    let (stack, runner) = embassy_net::new(
        interfaces.station,
        embassy_net::Config::dhcpv4(Default::default()),
        STACK_RESOURCES.uninit().write(StackResources::new()),
        random_u64(),
    );
    spawner.spawn(connect(controller).unwrap());
    spawner.spawn(run_stack(runner).unwrap());
    spawner.spawn(crate::ntp::synchronize(stack).unwrap());

    let mut tcp = TcpClient::new(stack, TCP_STATE.init(TcpClientState::new()));
    tcp.set_timeout(Some(Duration::from_secs(10)));
    Some(HttpTransport {
        stack,
        tcp,
        dns: DnsSocket::new(stack),
    })
}

#[embassy_executor::task]
async fn connect(mut controller: WifiController<'static>) {
    loop {
        if controller.connect_async().await.is_ok() {
            println!("Wi-Fi connected.");
            let _ = controller.wait_for_disconnect_async().await;
            println!("Wi-Fi disconnected. Retrying.");
        } else {
            println!("Wi-Fi connection failed. Retrying.");
        }
        Timer::after_secs(5).await;
    }
}

#[embassy_executor::task]
async fn run_stack(mut runner: Runner<'static, Interface<'static>>) {
    runner.run().await;
}

pub fn random_u64() -> u64 {
    let rng = Rng::new();
    (u64::from(rng.random()) << 32) | u64::from(rng.random())
}
