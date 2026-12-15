# Planted findings: cw-test-rust

51 findings were put in this repo on purpose. CodeWatch should report every one of them. Same data for scripts: `expected-findings.json`.

| Type | Planted |
|---|---|
| SAST | 7 |
| SCA | 5 |
| CBOM | 12 |
| IaC | 16 |
| Secrets | 11 |

## SAST: flaws in the code

| # | CWE | Finding | Location |
|---|---|---|---|
| sast-01 | CWE-89 | SQL injection | `src/main.rs:13` |
| sast-02 | CWE-78 | OS command injection | `src/main.rs:21` |
| sast-03 | CWE-22 | Path traversal | `src/main.rs:26` |
| sast-04 | CWE-125 | Out-of-bounds read in unsafe code | `src/main.rs:30` |
| sast-05 | CWE-704 | Unsafe type conversion | `src/main.rs:34` |
| sast-06 | CWE-79 | Reflected XSS | `src/main.rs:38` |
| sast-07 | CWE-330 | Predictable token from the clock | `src/main.rs:42` |

## SCA: vulnerable dependencies

| # | Package | CVE | Location |
|---|---|---|---|
| sca-01 | libsqlite3-sys 0.20.1 | CVE-2022-35737 | `Cargo.lock` |
| sca-02 | time 0.1.43 | CVE-2020-26235 | `Cargo.lock` |
| sca-03 | regex 1.5.4 | CVE-2022-24713 | `Cargo.lock` |
| sca-04 | smallvec 0.6.13 | CVE-2021-25900 | `Cargo.lock` |
| sca-05 | rsa 0.9 | CVE-2023-49092 | `Cargo.lock` |

## CBOM: cryptography in use

| # | Asset | Location |
|---|---|---|
| cbom-01 | AES-256-GCM | `src/crypto_use.rs:12` |
| cbom-02 | 3DES-ECB | `src/crypto_use.rs:15` |
| cbom-03 | MD5 | `src/crypto_use.rs:20` |
| cbom-04 | SHA-1 | `src/crypto_use.rs:21` |
| cbom-05 | SHA-256 | `src/crypto_use.rs:22` |
| cbom-06 | HMAC-SHA-256 | `src/crypto_use.rs:24` |
| cbom-07 | RSA-1024 | `src/crypto_use.rs:28` |
| cbom-08 | RSA-2048 certificate | `qa-fixtures/crypto/certs/server.crt` |
| cbom-09 | RSA-1024 certificate signed with SHA-1 | `qa-fixtures/crypto/certs/weak.crt` |
| cbom-10 | RSA-2048 private key | `qa-fixtures/crypto/certs/server.key` |
| cbom-11 | RSA-1024 private key | `qa-fixtures/crypto/certs/weak.key` |
| cbom-12 | EC-P-256 private key | `qa-fixtures/crypto/certs/ec.key` |

## IaC: misconfigurations

| # | CodeWatch rule | Finding | Location |
|---|---|---|---|
| iac-01 | CW-IAC-AWS-24 | SSH open to the internet | `qa-fixtures/iac/main.tf:2` |
| iac-02 | CW-IAC-AWS-20 | Public S3 bucket | `qa-fixtures/iac/main.tf:12` |
| iac-03 | CW-IAC-AWS-17 | Publicly accessible database | `qa-fixtures/iac/main.tf:21` |
| iac-04 | CW-IAC-AWS-16 | Unencrypted database | `qa-fixtures/iac/main.tf:21` |
| iac-05 | CW-IAC-AWS-3 | Unencrypted volume | `qa-fixtures/iac/main.tf:29` |
| iac-06 | CW-IAC-AWS-62 | IAM policy allows everything | `qa-fixtures/iac/main.tf:35` |
| iac-07 | CW-IAC-K8S-16 | Privileged container | `qa-fixtures/iac/deployment.yaml:2` |
| iac-08 | CW-IAC-K8S-17 | Shares the host PID namespace | `qa-fixtures/iac/deployment.yaml:2` |
| iac-09 | CW-IAC-K8S-19 | Shares the host network | `qa-fixtures/iac/deployment.yaml:2` |
| iac-10 | CW-IAC-K8S-20 | Privilege escalation allowed | `qa-fixtures/iac/deployment.yaml:2` |
| iac-11 | CW-IAC-K8S-23 | Container runs as root | `qa-fixtures/iac/deployment.yaml:2` |
| iac-12 | CW-IAC-K8S-14 | Image uses the latest tag | `qa-fixtures/iac/deployment.yaml:2` |
| iac-13 | CW-IAC-DOCKER-7 | Base image uses the latest tag | `qa-fixtures/iac/Dockerfile:2` |
| iac-14 | CW-IAC-DOCKER-4 | ADD instead of COPY | `qa-fixtures/iac/Dockerfile:3` |
| iac-15 | CW-IAC-DOCKER-1 | SSH port exposed | `qa-fixtures/iac/Dockerfile:4` |
| iac-16 | CW-IAC-DOCKER-3 | Image runs as root | `qa-fixtures/iac/Dockerfile:1` |

## Secrets (all fake)

| # | Finding | Where | Location |
|---|---|---|---|
| secrets-01 | AWS access key ID | Current files | `qa-fixtures/secrets/app.env:2` |
| secrets-02 | AWS secret access key | Current files | `qa-fixtures/secrets/app.env:3` |
| secrets-03 | GitHub token | Current files | `qa-fixtures/secrets/app.env:4` |
| secrets-04 | Stripe key | Current files | `qa-fixtures/secrets/app.env:5` |
| secrets-05 | Slack webhook | Current files | `qa-fixtures/secrets/settings.yaml:2` |
| secrets-06 | Generic API key | Current files | `qa-fixtures/secrets/settings.yaml:3` |
| secrets-07 | Database password in a connection URL | Current files | `qa-fixtures/secrets/settings.yaml:4` |
| secrets-08 | Private key file | Current files | `qa-fixtures/crypto/certs/server.key:1` |
| secrets-09 | Private key file | Current files | `qa-fixtures/crypto/certs/weak.key:1` |
| secrets-10 | Private key file | Current files | `qa-fixtures/crypto/certs/ec.key:1` |
| secrets-11 | GitLab token, deleted but still in Git history | Git history only | `qa-fixtures/secrets/old-deploy.env:1` |

## Must not be reported

Safe code next to the flaws. A finding here is a false positive.

- `src/main.rs:17`: Parameterized query (not CWE-89)
- `qa-fixtures/secrets/app.env:6`: Placeholder, not a secret

## What else a scan shows

- One planted file can trigger more than one rule. The IaC files, for example, also trigger best-practice checks that are not listed here.
- A vulnerable package usually has more CVEs than the one listed.
