# Cargo

## Version

```powershell
cargo --version
```

## Create Project

```powershell
cargo new <project_name>
cd <project_name>
```

### Convert a folder into a Cargo Project

```powershell
cargo init
```

## Build Project

```powershell
cargo build
```

Output executable is placed in:

```
target/debug/<project_name>
```

## Checking for Errors

A command checking if there are errors in the project. Checking for errors is faster than trying to build the entire
thing while checking for errors. This will not generate a binary.

```powershell
cargo check
```

## Build and Run Project

```powershell
cargo run
```

This is an alias for:

```powershell
cargo build # (also does cargo check)
target/build/<project_name>
```

### Building with Optimizations

```powershell
cargo build --release
```

## Cargo Files

### Cargo.toml

check the file

### Source Folder

The folder where all source code lives.

#### Main file

The main file is `main.rs` and is located in `src/main.rs`.

### Cargo.lock

lists dependencies and their version. Used by cargo.