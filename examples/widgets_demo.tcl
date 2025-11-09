set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Ratatui TCL Widgets Demo"
puts "========================"
puts ""

ratatui::init

puts "1. Drawing text with borders..."
ratatui::draw "Welcome to Ratatui TCL!\n\nThis demonstrates the text drawing capability with a bordered paragraph widget.\n\nThe text is automatically wrapped to fit the terminal width."

after 3000

puts "2. Rendering a block widget..."
ratatui::render "Block Widget Demo"

after 3000

puts "3. Displaying a list..."
set items [list "Item 1" "Item 2" "Item 3" "Item 4" "Item 5"]
ratatui::list $items "Sample List"

after 3000

puts "4. Displaying a table..."
set rows [list \
    [list "Alice" "25" "Engineer"] \
    [list "Bob" "30" "Designer"] \
    [list "Charlie" "35" "Manager"] \
    [list "Diana" "28" "Developer"]]
ratatui::table $rows "Employee Table"

after 3000

puts "5. Displaying a progress gauge..."
ratatui::gauge 0.75 "75% Complete"

after 3000

puts "6. Displaying a bar chart..."
set chartData [list \
    [list "Jan" "45"] \
    [list "Feb" "78"] \
    [list "Mar" "32"] \
    [list "Apr" "91"] \
    [list "May" "56"]]
ratatui::barchart $chartData "Monthly Sales"

after 3000

puts "Cleaning up..."
ratatui::cleanup

puts ""
puts "Demo complete!"

