set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

puts "Progress demonstration..."

for {set i 0} {$i <= 100} {incr i 10} {
    set ratio [expr {$i / 100.0}]
    set label "$i% Complete"
    ratatui::gauge $ratio $label
    after 500
}

ratatui::cleanup

