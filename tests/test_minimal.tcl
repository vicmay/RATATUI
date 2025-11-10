#!/usr/bin/env tclsh

lappend auto_path [file dirname [info script]]

puts "Loading package..."
package require ratatui
puts "Package loaded"

puts "Calling init..."
ratatui::init
puts "Init complete"

puts "Calling poll_key with 100ms timeout..."
set key [ratatui::poll_key 100]
puts "poll_key returned"

puts "Result: '$key'"
puts "Length: [string length $key]"

puts "Calling cleanup..."
ratatui::cleanup
puts "Done"
