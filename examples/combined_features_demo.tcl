#!/usr/bin/env tclsh
# -*- coding: utf-8 -*-

# Combined Demo: Calendar, Styling, and Stateful Widgets
# This example demonstrates all three new features working together

# Ensure proper UTF-8 encoding
fconfigure stdout -encoding utf-8
fconfigure stderr -encoding utf-8

# Load the ratatui package
load ./libratatuitcl.so

# Initialize terminal
ratatui::init

# ============================================================================
# PART 1: Calendar Widget
# ============================================================================

# Show current month calendar
ratatui::calendar 2025 11 9 "November 2025"
after 2000

# Show next month
ratatui::calendar 2025 12 25 "December 2025 - Christmas"
after 2000

# ============================================================================
# PART 2: Styling System
# ============================================================================

# Create a variety of custom styles
ratatui::style::create "critical" "red" "black" "bold"
ratatui::style::create "ok" "green" "" "bold"
ratatui::style::create "attention" "yellow" "black" "bold|italic"
ratatui::style::create "note" "cyan" "" ""
ratatui::style::create "selected" "black" "cyan" "bold"

# ============================================================================
# PART 3: Stateful List Widget with Custom Styles
# ============================================================================

# Create task list with different priorities
set tasks [list \
    "\[CRITICAL\] Fix critical bug in production" \
    "\[WARNING\] Review pull request #42" \
    "\[INFO\] Update documentation" \
    "\[TODO\] Plan next sprint" \
    "\[DONE\] Clean up old branches" \
]

ratatui::list::state::create "tasks"

# Show tasks with critical style
ratatui::list::state::select "tasks" 0
ratatui::list::stateful $tasks "tasks" "Task List - Critical Priority" "critical"
after 1500

# Show tasks with attention style
ratatui::list::state::select "tasks" 1
ratatui::list::stateful $tasks "tasks" "Task List - Needs Attention" "attention"
after 1500

# Show tasks with ok style
ratatui::list::state::select "tasks" 2
ratatui::list::stateful $tasks "tasks" "Task List - In Progress" "ok"
after 1500

# ============================================================================
# PART 4: Stateful Table Widget with Custom Styles
# ============================================================================

# Create project status table
set projects [list \
    [list "Website Redesign" "In Progress" "75%"] \
    [list "Mobile App" "Planning" "10%"] \
    [list "API Migration" "Completed" "100%"] \
    [list "Database Upgrade" "Blocked" "30%"] \
    [list "Security Audit" "In Progress" "50%"] \
]

ratatui::table::state::create "projects"

# Iterate through projects with appropriate styles
for {set i 0} {$i < [llength $projects]} {incr i} {
    ratatui::table::state::select "projects" $i
    set project [lindex $projects $i]
    set status [lindex $project 1]
    
    # Choose style based on status
    switch $status {
        "Completed" { set style "ok" }
        "Blocked" { set style "critical" }
        "Planning" { set style "note" }
        default { set style "attention" }
    }
    
    ratatui::table::stateful $projects "projects" "Project Status Dashboard" $style
    after 1000
}

# ============================================================================
# PART 5: Menu Navigation Demo
# ============================================================================

# Create menu items
set menu [list \
    "1. View Dashboard" \
    "2. Create New Task" \
    "3. Settings" \
    "4. Calendar View" \
    "5. Exit" \
]

ratatui::list::state::create "menu"
ratatui::style::create "menu_style" "white" "blue" "bold"

# Simulate menu navigation
for {set i 0} {$i < [llength $menu]} {incr i} {
    ratatui::list::state::select "menu" $i
    ratatui::list::stateful $menu "menu" "Main Menu - Use Arrow Keys" "menu_style"
    after 800
}

# Show final calendar
ratatui::calendar 2025 11 "" "Thank you for trying the new features!"
after 2000

# Cleanup
ratatui::cleanup
