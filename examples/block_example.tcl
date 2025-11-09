set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

ratatui::block "Block with Borders" all
after 2000

ratatui::block "Block without Borders" none
after 2000

ratatui::cleanup

