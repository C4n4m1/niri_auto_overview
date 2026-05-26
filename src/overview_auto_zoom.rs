use kdl::{self, KdlDocument, KdlEntry, KdlValue};
use niri_ipc::Event;
use std::fs;
use std::path::PathBuf;

pub fn handle_event(event: &Event, setting_obj: &mut KdlDocument, config_path: &PathBuf) {
    if let Event::WorkspacesChanged { workspaces } = event {
        let nb_workspace = workspaces.len() as u32;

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
        fs::write(config_path, setting_obj_str).expect("Failed to write to config file");
    }
}
