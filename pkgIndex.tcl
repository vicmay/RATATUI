if {[string equal $::tcl_platform(platform) "windows"]} {
    set libname "ratatuitcl.dll"
} elseif {[string equal $::tcl_platform(os) "Darwin"]} {
    set libname "libratatuitcl.dylib"
} else {
    set libname "libratatuitcl.so"
}

package ifneeded ratatui 0.1.0 [list load [file join $dir $libname] Ratatuitcl]

