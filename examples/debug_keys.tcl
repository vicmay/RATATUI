#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Key Debug Tool"
puts "Press keys to see what events are generated"
puts "Press 'q' to quit"
puts ""

ratatui::init

set running 1
set eventLog [list]

proc drawDebug {eventLog} {
    set msg "Key Event Debugger\n"
    append msg "==================\n\n"
    append msg "Press any key to see its event details\n"
    append msg "Press 'q' to quit\n\n"
    append msg "Recent Events:\n"
    append msg "--------------\n"
    
    if {[llength $eventLog] == 0} {
        append msg "(no events yet)\n"
    } else {
        set start [expr {max(0, [llength $eventLog] - 10)}]
        for {set i $start} {$i < [llength $eventLog]} {incr i} {
            append msg "[lindex $eventLog $i]\n"
        }
    }
    
    ratatui::paragraph $msg "Key Debugger" left
}

# Initial draw
drawDebug $eventLog

while {$running} {
    set event [ratatui::poll_event 50]
    
    if {$event != ""} {
        set parts [split $event]
        set type [lindex $parts 0]
        
        if {$type eq "key"} {
            set key [lindex $parts 1]
            
            # Log detailed information
            set info "Key: '$key'"
            append info " | Length: [string length $key]"
            append info " | Bytes: [binary encode hex [encoding convertto utf-8 $key]]"
            append info " | Parts: $parts"
            
            lappend eventLog $info
            
            # Check for quit
            if {$key eq "q"} {
                set running 0
            }
            
            drawDebug $eventLog
        } else {
            lappend eventLog "Non-key event: $event"
            drawDebug $eventLog
        }
    }
}

ratatui::cleanup

puts "\nEvent Log:"
foreach entry $eventLog {
    puts "  $entry"
}
