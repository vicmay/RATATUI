#!/usr/bin/env tclsh
# Test styling system - should show different colored text

load ./libratatuitcl.so

ratatui::init

# Create styles with different colors
ratatui::style::create "red_style" "red" "black" "bold"
ratatui::style::create "green_style" "green" "" "bold"
ratatui::style::create "yellow_style" "yellow" "" "bold"
ratatui::style::create "cyan_style" "cyan" "" ""

# Test 1: Red style
set items [list "ERROR: Critical failure" "ERROR: System down" "ERROR: Connection lost"]
ratatui::list::state::create "test1"
ratatui::list::state::select "test1" 0
ratatui::list::stateful $items "test1" "RED STYLE TEST - Should be red text" "red_style"
after 2000

# Test 2: Green style
set items [list "SUCCESS: Build complete" "SUCCESS: Tests passed" "SUCCESS: Deployed"]
ratatui::list::state::create "test2"
ratatui::list::state::select "test2" 1
ratatui::list::stateful $items "test2" "GREEN STYLE TEST - Should be green text" "green_style"
after 2000

# Test 3: Yellow style
set items [list "WARNING: Low disk space" "WARNING: High memory" "WARNING: Deprecated API"]
ratatui::list::state::create "test3"
ratatui::list::state::select "test3" 2
ratatui::list::stateful $items "test3" "YELLOW STYLE TEST - Should be yellow text" "yellow_style"
after 2000

# Test 4: Cyan style
set items [list "INFO: Server started" "INFO: Connected" "INFO: Loading config"]
ratatui::list::state::create "test4"
ratatui::list::state::select "test4" 1
ratatui::list::stateful $items "test4" "CYAN STYLE TEST - Should be cyan text" "cyan_style"
after 2000

ratatui::cleanup
puts "If you saw different colors (red, green, yellow, cyan) for the selected items, styling works!"
