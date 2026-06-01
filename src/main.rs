pub mod center_single_window;
pub mod overview_auto_zoom;

use kdl::{self, KdlDocument};
use niri_ipc::socket::Socket;
use niri_ipc::{Request, Response, Window};
use std::env;
use std::fs;
use std::path;

// TODO: ~ panic after Closed window

fn main() {
    let args: Vec<String> = env::args().collect();
    let verbose = args.contains(&"--verbose".to_string());

    let config_path = match env::home_dir() {
        Some(val) => val.join(path::Path::new(".config/niri/overview.kdl")),
        None => panic!("can't get home_dir"),
    };

    let settings_content = fs::read_to_string(&config_path).expect("Failed to read  content");
    let mut setting_obj: KdlDocument = settings_content.parse().expect("Failed to parse KDL");

    let mut socket = Socket::connect().expect("Can't connect to niri ipc");
    let reply = socket
        .send(Request::EventStream)
        .expect("Failed to get event stream from niri");

    let mut getters_socket = Socket::connect().expect("Can't connect to niri ipc");
    let mut windows_list: Vec<Window> = Default::default();

    if matches!(reply, Ok(Response::Handled)) {
        let mut read_event = socket.read_events();
        while let Ok(event) = read_event() {
            if verbose {
                println!("Received event: {event:?}");
            }
            center_single_window::handle_event(&event, &mut windows_list, &mut getters_socket);
            overview_auto_zoom::handle_event(&event, &mut setting_obj, &config_path);
        }
    }
}
