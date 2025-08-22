mod path_stack;
mod config_structs;
use crate::path_stack::PathStack;
use crate::config_structs::ConfigFile;

use config::{Config, File};
use notify::{Event, RecursiveMode, Result, Watcher};
use std::{collections::HashMap, path::Path, path::PathBuf, sync::mpsc, env, fs};

fn get_elem<T>(v: &mut Vec<T>, idx: usize) -> T {
    v.swap_remove(idx)
}

fn get_config() -> ConfigFile {
    let mut conf_path = PathBuf::from(env::var("HOME").expect("HOME env variable not set"));
    conf_path.push(".config/burner");

    if !conf_path.exists() {
        fs::create_dir_all(&conf_path).expect("Unable to create config directory");
    }

    conf_path.push("config.toml");

    if !conf_path.exists() {
        let template = r#"
[settings]
use_encryption = false
use_push_notification = false
log_mode = "debug"
memory_limit = "20G"
cd_mounting_path = "/mnt/cdrom"

[gpg]
gpg_pub_key_file_path = ""

[push_notification_settings]
push_over_api_token = ""
        "#;
        fs::write(&conf_path, template).expect("Unable to create config template");
        println!("Mock config created at {:?}", conf_path);
    }

    let settings = Config::builder()
        .add_source(File::from(conf_path))
        .build()
        .expect("Cannot build config");

    settings.try_deserialize::<ConfigFile>().expect("Cannot deserialize config")
}

fn main() -> Result<()> {
        
        //
        // check if sizecount > 20gib
        //    if yes: 
        //       burn, clear map
        // Read event
        // get file use size
        // save path on stack
        // get file size
        //

    let conf = get_config();

    let (tx, rx) = mpsc::channel::<Result<Event>>();

    let mut ps = PathStack::new();

    let mut watcher = notify::recommended_watcher(tx)?;

    watcher.watch(Path::new("./test/"), RecursiveMode::Recursive)?;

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
                                println!("Create {:?}", event.paths);
                                ps.push(get_elem(&mut event.paths, 0));  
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
                                println!("Modify {:?}", event.paths);
                                ps.push(get_elem(&mut event.paths, 0));  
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

