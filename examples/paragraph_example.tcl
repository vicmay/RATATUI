set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

ratatui::paragraph "This is a left-aligned paragraph with a title." "Left Aligned" left
after 2000

ratatui::paragraph "This is a center-aligned paragraph." "Center Aligned" center
after 2000

ratatui::paragraph "This is a right-aligned paragraph." "Right Aligned" right
after 2000

ratatui::cleanup

