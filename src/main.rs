mod path_stack;
mod config_structs;
use crate::path_stack::PathStack;
use crate::config_structs::ConfigFile;

use notify::{Event, RecursiveMode, Watcher};
use std::{collections::HashMap, path::Path, sync::mpsc};
use reqwest::{header::CONTENT_TYPE, Client};

fn get_elem<T>(v: &mut Vec<T>, idx: usize) -> T {
    v.swap_remove(idx)
}

pub fn send_push_notification(conf: &ConfigFile, days: i64) -> Result<(), Box<dyn std::error::Error>> {
    let mut params = HashMap::new();
    params.insert("token", conf.push().push_over_api_token());
    params.insert("user", conf.push().push_over_token());
    let message = format!("Threshhold has been reached, disk will now be archived after {} days. Please insert a new disk", days);
    params.insert("message", &message);

    let client = reqwest::blocking::Client::new();
    let res = client.post("https://api.pushover.net/1/messages.json")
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
        println!("Threshhold reached, begin writing to disk");
        let data_to_store = target.flush_and_return();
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
    let _ = target.push(get_elem(&mut event.paths, 0));  
}


fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {


    let conf: ConfigFile = ConfigFile::get_config();
        
    let (tx, rx) = mpsc::channel::<notify::Result<Event>>();

    let mut ps = PathStack::new();

    let mut watcher = notify::recommended_watcher(tx)?;
    
    for w in conf.settings().watching_paths() {
        watcher.watch(Path::new(w), RecursiveMode::Recursive)?;
    }

    for res in rx {
        match res {
            Ok(mut event) => {
                use notify::event::ModifyKind;
                use notify::event::CreateKind;
                use notify::event::EventKind::*;

                match &event.kind {
                    Create(create_kind) => { 
                        match create_kind {
                            CreateKind::File => {
                                handle_file_event(&mut event, &mut ps, &conf);
                            }
                            _ => {}
                        }
                    }

                    Remove(_) => { println!("Remove {:?}", event.paths); } // Does this make sense?
                                                                           // Maybe only look for
                                                                           // removal of stack
                                                                           // stored files and
                                                                           // remove them.
                    Modify(modify_kind) => {
                        match modify_kind {
                            ModifyKind::Data(_) | ModifyKind::Name(_) => {
                                handle_file_event(&mut event, &mut ps, &conf);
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

