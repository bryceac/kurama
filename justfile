PREFIX := "/usr/local"
BINDIR = PREFIX+"/bin"

build:
	cargo build --release
install:
    install "target/release/kurama" "$(bindir)/kurama"
uninstall:
	rm "$(bindir)/kurama"
clean:
	rm -rf target
