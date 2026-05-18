use kdl::{self, KdlDocument, KdlEntry, KdlValue};
use niri_ipc::socket::Socket;
use niri_ipc::{Event, Request, Response};
use std::env;
use std::fs;
use std::path;

fn main() {
    let args: Vec<String> = env::args().collect();
    let verbose = args.contains(&"--verbose".to_string());

    let config_path = match env::home_dir() {
        Some(val) => val.join(path::Path::new(".config/niri/overview.kdl")),
        None => panic!("can't get home_dir"),
    };
    println!("config_path : {config_path:?}");

    let settings_content = fs::read_to_string(&config_path).expect("Failed to read  content");
    // println!("config file content : \n {settings_content}");

    let mut socket = Socket::connect().expect("Can't connect to niri ipc");
    let reply = socket
        .send(Request::EventStream)
        .expect("Failed to get event stream from niri");

    let mut nb_workspace: u32;

    let mut setting_obj: KdlDocument = settings_content.parse().expect("Failed to parse KDL");

    if matches!(reply, Ok(Response::Handled)) {
        let mut read_event = socket.read_events();
        while let Ok(event) = read_event() {
            if verbose {
                println!("Received event: {event:?}");
            }

            if let Event::WorkspacesChanged { workspaces } = event {
                nb_workspace = workspaces.len() as u32;
                println!("Nombre de workspaces : {nb_workspace}");

                let zoom_val: &mut KdlEntry = setting_obj
                    .get_mut("overview")
                    .and_then(|ovw| ovw.children_mut().as_mut())
                    .and_then(|children| children.get_mut("zoom"))
                    .and_then(|node| node.entry_mut(0))
                    .expect("Failed to fetch zoom value from KDL config");

                let zoom_value_updated = match nb_workspace {
                    0..3 => 1.0,
                    3 => 0.65,
                    4 => 0.45,
                    5.. => 0.25,
                };

                zoom_val.set_value(KdlValue::Float(zoom_value_updated));
                zoom_val.clear_format();
                let setting_obj_str = setting_obj.to_string();
                fs::write(&config_path, setting_obj_str).expect("Failed to write to config file");
            }
        }
    }
}
