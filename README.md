# ZeroG
A **very** simplistic Physics Engine for Godot, mainly made for the game Vector Drift.

## Setup

- Clone Repo
- Compile with ```cargo build --release```
- Add ZeroG.dll and/or ZeroG.so in the Godot Project.
- add a ZeroG.gdextension file to your Godot Project.

Fill this in the .gdextension file:
```
[configuration]
entry_symbol = "gdext_rust_init"
compatibility_minimum = 4.1
reloadable = true #not needed if the libary is not being modified

[libraries]
windows =   "ZeroG.dll"    #relative path to the .dll/.so file
linux.x86_64 =   "ZeroG.so"
```

## Usage
call the ``update_physics()`` method of the ``PhysicsManager`` class every physics frame.
