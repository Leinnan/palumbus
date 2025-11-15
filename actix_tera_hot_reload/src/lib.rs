use notify::{Config, Event, RecommendedWatcher, RecursiveMode, Watcher};
use std::{
    path::Path,
    sync::{Arc, RwLock, mpsc},
    thread,
    time::Duration,
};
use tera::Tera;

pub fn create_tera(tera_path: impl AsRef<str>) -> Arc<RwLock<Tera>> {
    let tera = Tera::new(tera_path.as_ref()).expect("msg");
    let tera = Arc::new(RwLock::new(tera));
    tera
}

pub fn create_tera_with_watchers(
    tera_path: impl AsRef<str>,
    watch_path: impl AsRef<Path>,
) -> Arc<RwLock<tera::Tera>> {
    let tera = create_tera(tera_path);
    let tera_copy = tera.clone();
    let (tx, rx) = mpsc::channel();
    let watch_path = watch_path.as_ref().to_path_buf();

    // Clone the sender for the file watcher
    let watcher_tx = tx.clone();
    std::thread::spawn(move || {
        let mut watcher = RecommendedWatcher::new(
            move |res: Result<Event, notify::Error>| match res {
                Ok(event) => {
                    let ss = match event.kind {
                        notify::EventKind::Modify(_)
                        | notify::EventKind::Create(_)
                        | notify::EventKind::Remove(_) => true,
                        _ => false,
                    };
                    if ss {
                        let _ = watcher_tx.send(event);
                    }
                }
                Err(e) => {
                    eprintln!("Error watching file: {}", e);
                }
            },
            Config::default(),
        )
        .expect("Failed to watch");

        if let Err(e) = watcher.watch(&watch_path, RecursiveMode::Recursive) {
            eprintln!("Failed to start watching directory: {}", e);
            return;
        }

        // info!("File watcher started for directory: {:?}", watch_path);

        // Keep the watcher alive
        loop {
            thread::sleep(Duration::from_secs(1));
        }
    });

    std::thread::spawn(move || {
        loop {
            let mut any_event = false;
            while let Ok(_) = rx.try_recv() {
                any_event = true;
            }
            if any_event {
                if let Ok(mut tera_w) = tera.try_write() {
                    _ = tera_w.full_reload();
                }
            }
            thread::sleep(Duration::from_secs(1));
        }
    });
    tera_copy
}
