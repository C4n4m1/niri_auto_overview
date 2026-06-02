use niri_ipc::socket::Socket;
use niri_ipc::{Action, Event, Request, Response, Window};

pub fn get_windows(socket: &mut Socket) -> Vec<Window> {
    let res: Response;
    match socket.send(Request::Windows) {
        Ok(Ok(response)) => res = response,
        Ok(Err(message)) => panic!("{message}"),
        Err(err) => panic!("{err}"),
    }

    match res {
        Response::Windows(windows) => {
            dbg!(
                &windows
                    .iter()
                    .map(|win| (win.id, win.title.clone(), win.workspace_id))
                    .collect::<Vec<(u64, Option<String>, Option<u64>)>>()
            );
            return windows.to_vec();
        }
        _ => panic!("Failed to get windows list from niri_ipc"),
    }
}

pub fn handle_event(event: &Event, windows_list: &mut Vec<Window>, socket: &mut Socket) {
    match &event {
        Event::WindowsChanged { windows } => {
            *windows_list = windows.to_vec();
            println!("WindowsChanged");
        }
        Event::WindowOpenedOrChanged { window } => {
            println!("Window opened or changed : {} ", &window.id);
            // println!("window_with_same_workspace : {window_with_same_workspace}");
            match window.workspace_id {
                None => {}
                Some(w_id) => {
                    let window_with_same_workspace = windows_list
                        .iter()
                        .filter(|w| w.workspace_id == Some(w_id))
                        .count() as u64;
                    if window_with_same_workspace == 0 {
                        _ = &mut socket
                            .send(Request::Action(Action::CenterColumn {}))
                            .expect("Failed to get event stream from niri");
                    }
                }
            }
            *windows_list = get_windows(socket);
        }
        Event::WindowClosed { id } => {
            println!("Window Closed : {id} ");
            let workspace_id: Option<u64> = windows_list
                .iter()
                .find(|win| win.id == *id)
                .and_then(|win| win.workspace_id);
            match workspace_id {
                None => {}
                Some(w_id) => {
                    let window_with_same_workspace = windows_list
                        .iter()
                        .filter(|w| w.workspace_id == Some(w_id))
                        .count() as u64;
                    if window_with_same_workspace == 2 {
                        _ = &mut socket
                            .send(Request::Action(Action::CenterColumn {}))
                            .expect("Failed to get event stream from niri");
                    }
                }
            }
            *windows_list = get_windows(socket);
        }
        Event::WindowLayoutsChanged { changes } => {
            println!("WindowLayoutsChanged");
            for (id, _) in changes {
                let workspace_id: Option<u64> = windows_list
                    .iter()
                    .find(|win| win.id == *id)
                    .and_then(|win| win.workspace_id);
                match workspace_id {
                    None => {}
                    Some(w_id) => {
                        let window_with_same_workspace = windows_list
                            .iter()
                            .filter(|w| w.workspace_id == Some(w_id))
                            .count()
                            as u64;
                        if window_with_same_workspace == 1 {
                            _ = &mut socket
                                .send(Request::Action(Action::CenterColumn {}))
                                .expect("Failed to get event stream from niri");
                        }
                    }
                }
            }
        }
        _ => {}
    }
}
