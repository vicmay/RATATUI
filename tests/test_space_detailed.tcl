#!/usr/bin/env tclsh

lappend auto_path [file dirname [info script]]

package require ratatui

puts "=== Detailed Space and Ctrl+C Test ==="
puts ""
puts "This test will check what keys are actually returned"
puts "Press Space, then Ctrl+C"
puts ""

ratatui::init

set spaceDetected 0
set ctrlcDetected 0
set eventCount 0
set maxEvents 5

puts "Waiting for events... (will capture 5 events)"
puts ""

while {$eventCount < $maxEvents} {
    set event [ratatui::poll_event 5000]
    
    if {$event != ""} {
        incr eventCount
        
        set parts [split $event]
        set type [lindex $parts 0]
        
        if {$type eq "key"} {
            set key [lindex $parts 1]
            
            puts "Event $eventCount:"
            puts "  Raw event: '$event'"
            puts "  Type: '$type'"
            puts "  Key: '$key'"
            puts "  Key length: [string length $key]"
            puts "  Key bytes (hex): [binary encode hex [encoding convertto utf-8 $key]]"
            
            if {$key eq " "} {
                puts "  >>> SPACE DETECTED <<<"
                set spaceDetected 1
            }
            
            if {$key eq "Ctrl+c"} {
                puts "  >>> CTRL+C DETECTED <<<"
                set ctrlcDetected 1
            }
            
            puts ""
        }
    }
}

ratatui::cleanup

puts "=== Results ==="
if {$spaceDetected} {
    puts "✓ Space was detected correctly"
} else {
    puts "✗ Space was NOT detected"
}

if {$ctrlcDetected} {
    puts "✓ Ctrl+c was detected correctly"
} else {
    puts "✗ Ctrl+c was NOT detected"
}
