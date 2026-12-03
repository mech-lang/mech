# Seed the first streamed matrix-vector update in registers

A checked one-column destination has a private final bank. Its first streamed producer dot updates every output cell, so use a positive-zero register for the original first addition. This removes the separate zero stores and initial reloads for nonempty shared axes. Preserve the positive-zero bank for an empty shared dimension. Keep subsequent row order, view proof, and bounded source allocation behavior.
