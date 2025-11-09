#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

# Example 1: Simple line gauge without title
ratatui::linegauge 0.35 "35% Complete"
after 1500

# Example 2: Line gauge with title
ratatui::linegauge 0.65 "Loading..." "Progress"
after 1500

# Example 3: Full line gauge
ratatui::linegauge 1.0 "Done!" "Complete"
after 1500

# Example 4: Animated progress
for {set i 0} {$i <= 100} {incr i 5} {
    set ratio [expr {$i / 100.0}]
    ratatui::linegauge $ratio "$i%" "Downloading"
    after 100
}

ratatui::cleanup
puts "LineGauge example complete"
