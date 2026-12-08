# Nucleo 


## Details

Nucleo is a minimalistic todo/note taking application for multiple operating systems built with rust for its core functionalities and ratatui for the user interface layer 

## Tech Stack 

* For the user-interface : Ratatui
* For storing data : Sqlite Database
* For core functionalities like (file handling , etc) : Rust

## Contents :


```text
.
├── Cargo.lock
├── Cargo.toml
├── LICENSE
├── README.md
└── src
    ├── components      
    │   ├── new_screen
    │   ├── components.rs       -> consists of the ui components of the screen
    │   ├── events.rs           -> consists of the events supposed to take place duing a button press
    │   └── screen.rs           -> defines the layout of the screen
    │   ├── new_screen.rs
    │   ├── notes_screen
    │   │   ├── components.rs
    │   │   ├── events.rs
    │   │   └── screen.rs
    │   ├── notes_screen.rs
    │   ├── read_screen
    │   │   ├── components.rs
    │   │   ├── events.rs
    │   │   └── screen.rs
    │   ├── read_screen.rs
    │   ├── update_screen
    │   │   ├── components.rs
    │   │   ├── events.rs
    │   │   └── screen.rs
    │   └── update_screen.rs
    ├── components.rs
    ├── database            
    │   ├── actions.rs          -> database actions for CRUD operations
    │   └── schema.rs           -> database schema
    ├── database.rs
    ├── main.rs
    ├── states                  -> consists of struct and enums for state
    │   └── state.rs            -> consits of structs,enums and their implementation
    └── states.rs
```

## UI

<img width="1368" height="823" alt="image" src="https://github.com/user-attachments/assets/f94a8193-6127-4c8b-b608-d60e061f4ec4" />

<img width="1368" height="823" alt="image" src="https://github.com/user-attachments/assets/bba536f5-f472-445f-b170-4a62be8edc64" />


## Installation

1. Download the executable for the relevant operating system from the latest <a href="https://github.com/JDanielSecOps/Nucleo/releases/tag/v1.0">releases</a>
2. run the following commands for

### Windows

```text

    nucleo.exe

```
### Linux



```text
    
    chmod +x nucleo
    mv nucleo ~/.local/bin
    nucleo

```

### Mac Os

```text

    no testing done here (so cannot add instructions)
    kindly git clone the repo and build the executable 
    according to your apple os

```

3. enjoy ;)

## Note

the database will be present in the following locations for the given operating systems



| Platform |	Value |	Location |
| --       | --       | --      |
|Linux	   | $XDG_DATA_HOME or $HOME/.local/share |/home/alice/.local/share/nucleo/note.db |
|macOS	   | $HOME/Library/Application Support	|/Users/Alice/Library/Application Support/nucleo/note.db |
|Windows   | {FOLDERID_LocalAppData}	|C:\Users\Alice\AppData\Local\nucleo\note.db |


## Contributions

For contributions,features or issues kindly open a pull request or issue