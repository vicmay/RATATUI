set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Ratatui TCL Comprehensive Demo"
puts "=============================="
puts ""

ratatui::init

puts "1. Block widget..."
ratatui::block "Sample Block" all
after 2000

puts "2. Paragraph widget..."
ratatui::paragraph "This is a sample paragraph that demonstrates text rendering with automatic wrapping and alignment options." "Paragraph Demo" center
after 2000

puts "3. List widget..."
set items [list "Item 1" "Item 2" "Item 3" "Item 4"]
ratatui::list $items "Sample List"
after 2000

puts "4. Table widget..."
set rows [list \
    [list "Name" "Age" "City"] \
    [list "Alice" "25" "New York"] \
    [list "Bob" "30" "London"] \
    [list "Charlie" "35" "Paris"]]
ratatui::table $rows "Employee Table"
after 2000

puts "5. Gauge widget..."
ratatui::gauge 0.65 "65% Complete"
after 2000

puts "6. Bar Chart widget..."
set chartData [list \
    [list "Jan" "100"] \
    [list "Feb" "150"] \
    [list "Mar" "200"] \
    [list "Apr" "175"]]
ratatui::barchart $chartData "Monthly Sales"
after 2000

puts "7. Sparkline widget..."
set sparkData [list 10 20 15 25 30 20 35 40 30 25]
ratatui::sparkline $sparkData "Trend Line"
after 2000

puts "8. Tabs widget..."
set tabs [list "Tab 1" "Tab 2" "Tab 3"]
ratatui::tabs $tabs 0
after 2000

puts "9. Scrollbar widget..."
ratatui::scrollbar vertical 100 25 10
after 2000

puts "10. Layout widget..."
set constraints [list "Percentage(50)" "Percentage(50)"]
ratatui::layout horizontal $constraints
after 2000

puts "11. Clear screen..."
ratatui::clear
after 1000

puts "Cleaning up..."
ratatui::cleanup

puts ""
puts "Demo complete!"

