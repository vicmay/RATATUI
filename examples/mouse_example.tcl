#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Mouse Input Example"
puts "Move mouse, click, drag, scroll - press 'q' to quit"
puts ""

ratatui::init

set running 1
set eventCount 0

while {$running} {
    ratatui::clear
    
    # Display instructions
    set msg "Mouse Input Demo\n\n"
    append msg "Event Count: $eventCount\n\n"
    append msg "Try:\n"
    append msg "- Move mouse\n"
    append msg "- Click left/right/middle button\n"
    append msg "- Drag with mouse button\n"
    append msg "- Scroll wheel\n\n"
    append msg "Press 'q' key to quit"
    
    ratatui::paragraph $msg "Mouse Demo" center
    
    # Poll for mouse events (100ms timeout)
    set mouse [ratatui::poll_mouse 100]
    
    if {$mouse != ""} {
        incr eventCount
        
        # Parse mouse event
        set parts [split $mouse]
        set type [lindex $parts 0]
        
        ratatui::clear
        set info "Mouse Event #$eventCount\n\n"
        append info "Type: $type\n"
        append info "Full event: $mouse\n\n"
        append info "Press 'q' to quit"
        ratatui::paragraph $info "Mouse Event" center
        
        after 500
    }
    
    # Check for 'q' key to quit
    set key [ratatui::poll_key 0]
    if {$key eq "q"} {
        set running 0
    }
}

ratatui::cleanup
puts "Mouse example complete. Total events: $eventCount"
