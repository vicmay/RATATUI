#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

puts stderr "About to call init..."
if {[catch {ratatui::init} err]} {
    puts stderr "ERROR in init: $err"
    exit 1
}
puts stderr "Init complete"

# Wait 2 full seconds after init
puts stderr "Waiting 2 seconds..."
after 2000
puts stderr "Wait complete"

# Now poll with a 2 second timeout
puts stderr "About to call poll_key..."
set key [ratatui::poll_key 2000]
puts stderr "poll_key returned"

puts stderr "About to cleanup..."
ratatui::cleanup
puts stderr "Cleanup complete"

if {$key != ""} {
    set bytes [encoding convertto utf-8 $key]
    set hexStr ""
    foreach byte [split $bytes ""] {
        binary scan $byte cu val
        append hexStr [format "%02x " $val]
    }
    puts "ERROR: Got unexpected key: '$key' length=[string length $key] hex=\[$hexStr\]"
    puts "This should not happen - no key was pressed!"
} else {
    puts "SUCCESS: No key received (as expected)"
}
