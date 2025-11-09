set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

set data [list \
    [list "Product A" "100" "In Stock"] \
    [list "Product B" "50" "Low Stock"] \
    [list "Product C" "0" "Out of Stock"] \
    [list "Product D" "200" "In Stock"] \
    [list "Product E" "25" "Low Stock"]]

ratatui::table $data "Inventory Status"

after 5000

ratatui::cleanup

