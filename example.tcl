set scriptDir [file dirname [file normalize [info script]]]
lappend auto_path $scriptDir

package require ratatui

puts "Initializing Ratatui terminal..."
ratatui::init

puts "Drawing text to terminal..."
ratatui::draw "Welcome to Ratatui TCL!\n\nThis is a simple example demonstrating the Ratatui TCL wrapper.\n\nYou can create terminal user interfaces from TCL using this extension."

after 3000

puts "Rendering a block widget with title..."
ratatui::render "Ratatui TCL - Block Widget"

after 3000

puts "Displaying a list..."
set items [list "First item" "Second item" "Third item"]
ratatui::list $items "Sample List"

after 3000

puts "Cleaning up..."
ratatui::cleanup

puts "Done!"

