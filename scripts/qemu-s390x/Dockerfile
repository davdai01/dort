FROM alpine:3.23@sha256:469c9ea410b9215eaee7976ba6c0639039b444be8e5d638f7abbada189971eb2 AS build
RUN apk add --no-cache bash build-base glib-dev glib-static linux-headers ninja pcre2-dev pcre2-static pkgconf python3 zlib-dev zlib-static
ADD --checksum=sha256:2aa0e420e4ea89ea34a833f4c4eced96a35b51a9ee8568b232692729b60b064d \
	https://download.qemu.org/qemu-10.2.3.tar.xz /src/
# The s390x target_stat lacks TARGET_STAT_HAVE_NSEC, so fstat returns zero timestamp nanoseconds.
COPY stat-nsec.patch /src/
WORKDIR /src/qemu-10.2.3
RUN tar -xJf ../qemu-10.2.3.tar.xz -C .. \
	&& patch -p1 < ../stat-nsec.patch \
	&& ./configure --static --target-list=s390x-linux-user --disable-debug-info --with-pkgversion=dort-stat-nsec \
	&& make -j"$(nproc)" qemu-s390x \
	&& build/qemu-s390x --version

FROM tonistiigi/binfmt@sha256:400a4873b838d1b89194d982c45e5fb3cda4593fbfd7e08a02e76b03b21166f0
COPY --from=build /src/qemu-10.2.3/build/qemu-s390x /usr/bin/qemu-s390x
