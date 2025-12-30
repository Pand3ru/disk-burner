mod path_stack;
mod config_structs;
mod util;
use crate::path_stack::PathStack;
use crate::config_structs::ConfigFile;
use crate::util::LoggingManager;

use notify::{Event, RecursiveMode, Watcher};
use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}, sync::{atomic::AtomicI8, mpsc}};
use reqwest::{header::CONTENT_TYPE};

pub fn send_push_notification(conf: &ConfigFile, days: i64) -> Result<(), Box<dyn std::error::Error>> {
    let mut params = HashMap::new();
    params.insert("token", conf.push().push_over_api_token());
    params.insert("user", conf.push().push_over_token());
    let message = format!("Threshhold has been reached, disk will now be archived after {} days. Please feed me a yummy new disk", days);
    params.insert("message", &message);

    let client = reqwest::blocking::Client::new();
    let res = client.post("httpath_stack://api.pushover.net/1/messages.json")
        .header(CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(serde_urlencoded::to_string(&params)?)
        .send()?;

    if !res.status().is_success() {
        return Err(format!("Push failed with status: {}", res.status()).into());
    }

    Ok(())
}

fn handle_file_event(event: &mut Event, target: &mut PathStack, conf: &ConfigFile) {
    if conf.settings().memory_limit() <= target.total_bytes() {
        LoggingManager::info("Threshhold reached, begin writing to disk".to_string());
        // find drive
        // copy files to tmp dir
        // zip and potentially encrypt
        // create iso image
        // burn + eject
        // send push not
        // delete tmp dir

        if conf.settings().use_push_notification() {
            println!("sending message");
            let _ = send_push_notification(&conf, target.days_passed());
        }
    }
    
    println!("Create {:?}", event.paths);
    if let Some(path) = event.paths.first() {
        let _ = target.push(path.to_path_buf());  
    }
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let conf: ConfigFile = ConfigFile::get_config();

    let (tx, rx) = mpsc::channel::<notify::Result<Event>>();

    let mut path_stack = PathStack::new();

    let mut directory_stack: HashSet<PathBuf> = HashSet::new();

    let mut watcher = notify::recommended_watcher(tx)?;
    
    for w in conf.settings().watching_paths() {
        watcher.watch(Path::new(w), RecursiveMode::Recursive)?;
    }

    for res in rx {
        match res {
            Ok(mut event) => {
                use notify::event::ModifyKind;
                use notify::event::CreateKind;
                use notify::event::RemoveKind;
                use notify::event::EventKind::*;

                match &event.kind {
                    Create(create_kind) => { 
                        match create_kind {
                            CreateKind::File => {
                                handle_file_event(&mut event, &mut path_stack, &conf);
                            }

                            CreateKind::Folder => {
                                if let Some(path) = event.paths.first() {
                                    directory_stack.insert(path.to_path_buf());
                                }
                            }
                            _ => {}
                        }
                    }

                    Remove(remove_kind) => {
                        match remove_kind {
                            RemoveKind::File => {
                                if let Some(path) = event.paths.first() {
                                    path_stack.remove_elem(path.to_path_buf());
                                }
                            }

                            RemoveKind::Folder => {
                                if let Some(path) = event.paths.first() {
                                    directory_stack.remove(path);
                                }
                            }
                            _ => {}
                        }
                    } 

                    Modify(modify_kind) => {
                        match modify_kind {
                            ModifyKind::Data(_) | ModifyKind::Name(_) => {
                                handle_file_event(&mut event, &mut path_stack, &conf);
                            }
                            _ => {}
                        }
                    }
                    _ => {}
                }
            },
            Err(e) => println!("watch error {:?}", e),
        }
    }
    Ok(())
}

