FROM mcr.microsoft.com/devcontainers/rust:latest

COPY corpo-root-ca.crt /usr/local/share/ca-certificates/corpo-root-ca.crt

RUN update-ca-certificates
