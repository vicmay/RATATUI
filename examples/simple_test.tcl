#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Initializing..."
ratatui::init

puts "Showing message..."
ratatui::paragraph "Hello World" "Test" center

puts "Waiting 3 seconds..."
after 3000

puts "Cleaning up..."
ratatui::cleanup

puts "Done"
