PREFIX := "/usr/local"
BINDIR := PREFIX+"/bin"

build:
	cargo build --release
install:
    install "target/release/kurama" "{{BINDIR}}/kurama"
uninstall:
	rm "{{BINDIR}}/kurama"
clean:
	rm -rf target
