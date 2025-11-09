#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

# Example 1: All borders (default)
ratatui::block "All Borders" "all"
after 1500

# Example 2: No borders
ratatui::block "No Borders" "none"
after 1500

# Example 3: Top and bottom only
ratatui::block "Top and Bottom" "top|bottom"
after 1500

# Example 4: Left and right only
ratatui::block "Left and Right" "left|right"
after 1500

# Example 5: Top only
ratatui::block "Top Only" "top"
after 1500

# Example 6: Bottom and right
ratatui::block "Bottom and Right" "bottom|right"
after 1500

# Example 7: Three sides (no bottom)
ratatui::block "Three Sides" "top|left|right"
after 1500

ratatui::cleanup
puts "Custom borders example complete"
