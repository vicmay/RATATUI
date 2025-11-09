#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Testing set_tcl_result_string function"
puts "========================================"

# Test 1: Call poll_key with 0 timeout (should return empty immediately)
puts "\nTest 1: poll_key with 0ms timeout (should return empty string)"
ratatui::init

set result [ratatui::poll_key 0]
puts "Result: '$result'"
puts "Length: [string length $result]"
puts "Is empty: [expr {$result eq \"\"}]"

# Show hex bytes
if {$result != ""} {
    set keyBytes [encoding convertto utf-8 $result]
    set hexBytes ""
    foreach byte [split $keyBytes ""] {
        append hexBytes [format "%02x " [scan $byte %c]]
    }
    puts "Hex bytes: $hexBytes"
}

ratatui::cleanup
puts "\nTest complete"
