set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

set tabs [list "Home" "Settings" "About" "Help"]
ratatui::tabs $tabs 1

after 3000

ratatui::cleanup

