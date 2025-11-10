#!/usr/bin/env tclsh

# Load the ratatui package
load ./libratatuitcl.so

# Initialize terminal
ratatui::init

# Create custom styles
ratatui::style::create "error" "red" "black" "bold"
ratatui::style::create "success" "green" "" "bold"
ratatui::style::create "warning" "yellow" "" "bold|italic"
ratatui::style::create "info" "cyan" "" "italic"
ratatui::style::create "highlight" "black" "yellow" "bold"

# Display a list with custom error style
set items [list "Error: File not found" "Error: Permission denied" "Error: Connection timeout"]
ratatui::list::state::create "error_state"
ratatui::list::state::select "error_state" 1
ratatui::list::stateful $items "error_state" "Error Log" "error"
after 2000

# Display a list with success style
set items [list "Build completed" "Tests passed" "Deployment successful"]
ratatui::list::state::create "success_state"
ratatui::list::state::select "success_state" 0
ratatui::list::stateful $items "success_state" "Success Messages" "success"
after 2000

# Display a list with warning style
set items [list "Low disk space" "High memory usage" "Deprecated API used"]
ratatui::list::state::create "warning_state"
ratatui::list::state::select "warning_state" 2
ratatui::list::stateful $items "warning_state" "Warnings" "warning"
after 2000

# Display a list with info style
set items [list "Server started on port 8080" "Connected to database" "Loading configuration"]
ratatui::list::state::create "info_state"
ratatui::list::state::select "info_state" 1
ratatui::list::stateful $items "info_state" "Information" "info"
after 2000

# Display a list with highlight style
set items [list "Option 1" "Option 2" "Option 3" "Option 4"]
ratatui::list::state::create "highlight_state"
ratatui::list::state::select "highlight_state" 2
ratatui::list::stateful $items "highlight_state" "Menu" "highlight"
after 2000

# Cleanup
ratatui::cleanup
