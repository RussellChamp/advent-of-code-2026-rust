FROM mcr.microsoft.com/devcontainers/rust:latest

COPY corpo-root-ca.crt /usr/local/share/ca-certificates/corpo-root-ca.crt

RUN update-ca-certificates

ENV SSL_CERT_FILE=/etc/ssl/certs/ca-certificates.crt \
    SSL_CERT_DIR=/etc/ssl/certs

RUN cargo install aoc-cli

RUN chown -R vscode:rustlang /usr/local/cargo
