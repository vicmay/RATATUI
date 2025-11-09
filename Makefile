.PHONY: all clean build test install

CARGO = cargo
TCLSH = tclsh
UNAME := $(shell uname)
ifeq ($(UNAME), Darwin)
    LIBNAME = libratatuitcl.dylib
else ifeq ($(OS), Windows_NT)
    LIBNAME = ratatuitcl.dll
else
    LIBNAME = libratatuitcl.so
endif
PKGDIR = $(CURDIR)

all: build

build:
	$(CARGO) build --release
	cp target/release/$(LIBNAME) .

clean:
	$(CARGO) clean
	rm -f $(LIBNAME) libratatuitcl.so libratatuitcl.dylib ratatuitcl.dll

test: build
	TCLLIBPATH="$(PKGDIR)" $(TCLSH) tests/basic_test.tcl

install: build
	@if [ -z "$(prefix)" ]; then \
		echo "Error: prefix not set. Use: make install prefix=/usr/local"; \
		exit 1; \
	fi
	@echo "Installation directory: $(DESTDIR)$(prefix)/lib/tcl/ratatui"
	@mkdir -p $(DESTDIR)$(prefix)/lib/tcl/ratatui
	cp $(LIBNAME) $(DESTDIR)$(prefix)/lib/tcl/ratatui/
	cp pkgIndex.tcl $(DESTDIR)$(prefix)/lib/tcl/ratatui/

