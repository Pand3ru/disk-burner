# Disk Burner util to handle your backup need

## Features
- GPG encrypted content
- Config to determine threshhold, path, and push notification cofiguration

## todo
- migrate to hashlist/hashmap -> PathStack would profite from a HashMap, where a filepath is mapped to its file size
- improve error handling and consistency -> Parameter should always use the borrowed variant (in this case Path instead of PathBuf). Properties should however use the owned variant
- handle file removal
    - more logging

- PathBuf move in den PathStack funktionen, weil ownership bei PathStack liegt, nicht in main/event.

- google how to implement Copy trait for attributes... -> #[derive(Copy)]
- google how lifetime parameters work
- google how to initialize global variables properly


## second script
- raspi mit knoepen: rohling, mdisc, abort, reset
- nimmt alle rohlinge, speicher daten
- wenn fertig: nimm mdisc und brenn die
- led mit fehler oder ob geklappt hat



