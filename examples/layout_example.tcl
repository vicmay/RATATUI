set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

set constraints [list "Percentage(50)" "Percentage(50)"]
ratatui::layout horizontal $constraints

after 3000

set constraints [list "Percentage(33)" "Percentage(33)" "Percentage(34)"]
ratatui::layout vertical $constraints

after 3000

ratatui::cleanup

