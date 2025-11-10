#!/usr/bin/env tclsh

# Load the ratatui package
load ./libratatuitcl.so

# Initialize terminal
ratatui::init

# Display calendar for November 2025 with day 9 selected
ratatui::calendar 2025 11 9 "November 2025"
after 2000

# Display calendar for December 2025 without selection
ratatui::calendar 2025 12 "" "December 2025"
after 2000

# Display calendar for current month (January 2025)
ratatui::calendar 2025 1 15 "January 2025"
after 2000

# Display calendar without title
ratatui::calendar 2024 12 25
after 2000

# Cleanup
ratatui::cleanup
