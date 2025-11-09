#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Simple interactive test"
puts "Press a key within 5 seconds..."
flush stdout

ratatui::init

# Wait for a single key press with 5 second timeout
set key [ratatui::poll_key 5000]

ratatui::cleanup

if {$key eq ""} {
    puts "No key pressed (timeout)"
} else {
    puts "Key pressed: '$key'"
    puts "Key length: [string length $key]"
    
    # Show hex bytes
    set keyBytes [encoding convertto utf-8 $key]
    set hexBytes ""
    foreach byte [split $keyBytes ""] {
        append hexBytes [format "%02x " [scan $byte %c]]
    }
    puts "Hex bytes: $hexBytes"
}

puts "Test complete"
