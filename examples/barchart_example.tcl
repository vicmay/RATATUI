set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

set salesData [list \
    [list "Q1" "1250"] \
    [list "Q2" "1890"] \
    [list "Q3" "2100"] \
    [list "Q4" "1750"]]

ratatui::barchart $salesData "Quarterly Sales Report"

after 5000

ratatui::cleanup

