#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

ratatui::init

# Wait a moment
after 500

set key [ratatui::poll_key 1000]

ratatui::cleanup

if {$key != ""} {
    set bytes [encoding convertto utf-8 $key]
    set hexStr ""
    foreach byte [split $bytes ""] {
        binary scan $byte cu val
        append hexStr [format "%02x " $val]
    }
    puts "Got key: '$key' length=[string length $key] hex=\[$hexStr\]"
} else {
    puts "No key received (empty string)"
}

puts "Test complete"
