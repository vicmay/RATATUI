#!/usr/bin/env tclsh

set scriptDir [file dirname [file normalize [info script]]]
set libDir [file dirname $scriptDir]
lappend auto_path $libDir

package require ratatui

set result [ratatui::test_string]

puts "Result: '$result'"
puts "Length: [string length $result]"

set bytes [encoding convertto utf-8 $result]
set hexStr ""
foreach byte [split $bytes ""] {
    binary scan $byte cu val
    append hexStr [format "%02x " $val]
}
puts "Hex: \[$hexStr\]"
