set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

set page 0
set pages [list "Welcome" "List" "Table" "Gauge" "Chart"]
set done 0

while {!$done} {
    ratatui::clear
    
    switch $page {
        0 {
            ratatui::paragraph "Welcome to Ratatui TCL Interactive Demo!\n\nUse arrow keys to navigate.\nPress 'q' to quit." "Welcome" center
        }
        1 {
            set items [list "Item 1" "Item 2" "Item 3" "Item 4"]
            ratatui::list $items "Sample List"
        }
        2 {
            set rows [list \
                [list "Name" "Age"] \
                [list "Alice" "25"] \
                [list "Bob" "30"]]
            ratatui::table $rows "Employee Table"
        }
        3 {
            ratatui::gauge 0.65 "65% Complete"
        }
        4 {
            set chartData [list \
                [list "Jan" "100"] \
                [list "Feb" "150"] \
                [list "Mar" "200"]]
            ratatui::barchart $chartData "Sales Chart"
        }
    }
    
    set key [ratatui::poll_key 100]
    if {$key == "Left"} {
        incr page -1
        if {$page < 0} {
            set page [expr {[llength $pages] - 1}]
        }
    } elseif {$key == "Right"} {
        incr page
        if {$page >= [llength $pages]} {
            set page 0
        }
    } elseif {$key == "q" || $key == "Esc"} {
        set done 1
    }
}

ratatui::cleanup

puts "Interactive demo complete!"

