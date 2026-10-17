ARG TARGET=aarch64-unknown-linux-musl
ARG RUNTIME=gcr.io/distroless/static-debian12:nonroot

FROM rust:1.98-slim AS build
ARG SERVICE
ARG TARGET
RUN apt-get update && apt-get install -y --no-install-recommends musl-tools gcc-aarch64-linux-gnu && \
    rustup target add ${TARGET}
WORKDIR /src
COPY . .
RUN cargo build --release --locked -p ${SERVICE} --target ${TARGET} && \
    cp target/${TARGET}/release/${SERVICE} /service

FROM ${RUNTIME}
COPY --from=build /service /usr/local/bin/service
USER 65532:65532
EXPOSE 8080
ENTRYPOINT ["/usr/local/bin/service"]
