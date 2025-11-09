#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts "Raw key debug - will capture 5 keys"
flush stdout

ratatui::init

for {set i 0} {$i < 5} {incr i} {
    puts stderr "Waiting for key $i..."
    flush stderr
    
    set key [ratatui::wait_key]
    
    # Get raw bytes
    set bytes [encoding convertto utf-8 $key]
    set hexStr ""
    foreach byte [split $bytes ""] {
        binary scan $byte cu val
        append hexStr [format "%02x " $val]
    }
    
    puts stderr "Key $i: length=[string length $key] hex=\[$hexStr\] str='$key'"
    flush stderr
}

ratatui::cleanup

puts "Done"
