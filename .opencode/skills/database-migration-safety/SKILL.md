---
name: database-migration-safety
description: Creates safe, reviewable PostgreSQL migrations for UCS.
compatibility: opencode
metadata:
  project: UCS
  version: "1.0"
---

# Migration Safety
Before writing: inspect all migrations and migration runner. Migrations should be ordered, repeatable only as the repository convention requires, least-privilege and safe for existing data. Consider expand/contract for schema changes, backfill batching, lock duration, defaults, constraints validation, index concurrently support where appropriate, and rollback limitations. Do not edit already-applied migrations unless explicitly authorized. Never reset production or user databases. Include migration verification against a fresh template and an upgrade path where feasible.
