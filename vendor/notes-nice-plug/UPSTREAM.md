# Private Notes wrapper

Copied from the official nice-plug 0.4.2 crate, archive SHA256
`3f47be74bed3e8aa17bb055d4ff89af1fb016aa0d2756cd9b6c029a3743676a5`.
The package is renamed and unpublished to keep the preview on its registry
dependency. The CLAP wrapper advances transport from the current transport
event's sample origin when splitting a block. The original process transport
still advances from sample zero. All other upstream files are unchanged.
