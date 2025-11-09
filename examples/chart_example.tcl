#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

# Example 1: Simple line chart
set data1 [list \
    [list 0 0] \
    [list 1 2] \
    [list 2 1] \
    [list 3 4] \
    [list 4 3] \
    [list 5 5]]

set dataset1 [list "Series 1" $data1]
ratatui::chart [list $dataset1] "Simple Line Chart"
after 2000

# Example 2: Multiple series
set data2 [list \
    [list 0 1] \
    [list 1 3] \
    [list 2 2] \
    [list 3 5] \
    [list 4 4] \
    [list 5 6]]

set dataset2 [list "Series 2" $data2]
ratatui::chart [list $dataset1 $dataset2] "Multiple Series"
after 2000

# Example 3: Sine wave
set sine_data {}
for {set i 0} {$i <= 20} {incr i} {
    set x [expr {$i * 0.5}]
    set y [expr {sin($x)}]
    lappend sine_data [list $x $y]
}

set sine_dataset [list "Sine Wave" $sine_data]
ratatui::chart [list $sine_dataset] "Sine Wave"
after 2000

# Example 4: Quadratic function
set quad_data {}
for {set i -10} {$i <= 10} {incr i} {
    set x [expr {$i * 0.5}]
    set y [expr {$x * $x}]
    lappend quad_data [list $x $y]
}

set quad_dataset [list "Quadratic" $quad_data]
ratatui::chart [list $quad_dataset] "Quadratic Function"
after 2000

ratatui::cleanup
puts "Chart example complete"
