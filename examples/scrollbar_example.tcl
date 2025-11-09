set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

ratatui::scrollbar vertical 100 20 10

after 3000

ratatui::cleanup

