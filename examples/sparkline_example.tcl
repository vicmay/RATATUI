set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

set data [list 10 25 15 30 20 35 25 40 30 45 35 50 40 45 35 30 25 20 15 10]
ratatui::sparkline $data "CPU Usage Over Time"

after 5000

ratatui::cleanup

