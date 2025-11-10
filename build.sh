#!/bin/bash
cd /home/user/CascadeProjects/RATATUI
cargo build --release
cp target/release/libratatuitcl.so .
