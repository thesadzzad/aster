# Security

**What Aster does to keep you safe, and what it leaves to you.**

## The defaults

| Thing | Default | Why |
|---|---|---|
| **Secure Boot** | **On** | The boot chain is verified. Something that tampers with it cannot run. |
| **CPU mitigations** | **On** | Protects against speculative-execution attacks. Costs some boot time. See [Boot chain](../02-Architecture/Boot%20chain.md). |
| **Full disk encryption** | Offered, not forced | Your call. The installer asks clearly. |
| **TPM measurement** | Available | The machine can refuse to boot if the chain changed. |
| **The socket** | Permissions checked | A program gets only what it asks for and is allowed. |
| **The password** | Never touches our code | PAM does the checking. |

## The trust chain

```
UEFI firmware (yours, or the manufacturer's)
    ↓ verifies
Signed UKI  ←  we sign this with our key, or yours
    ↓ contains
kernel · initramfs · microcode · boot options
    ↓ boots
astd
    ↓ starts
our compositor
    ↓ runs
the desktop
```

**Everything in the chain is signed as one unit.** There is no unsigned piece in the middle. If any part changes, the boot stops.

**We offer both key models:**
- **Microsoft's key** (via shim) — the default, because it works out of the box on most machines.
- **Your own key** — you generate it, you keep it. Nothing of ours is trusted by the machine except what you signed.

## Why `mitigations=off` exists but is off

CPU mitigations cost real time — on this machine, several seconds of kernel start. For some workloads (a server running an old game, a specific embedded task) that trade is worth it.

**It is off by default.** It is a lever, not a policy. The installer mentions it. We do not enable it for people.

## Sandboxing

| What | How |
|---|---|
| The compositor | Runs as your user. A crash loses your session, not the machine. |
| `astd` | Runs as your user, but owns the password conversation — so it is a separate process you cannot inspect. |
| The socket | Every client is identified. Scopes are enforced. |
| Sandboxed apps | The standard portal system. An app asks for access; you decide. |

## What we do *not* do

- **No telemetry.** None. There is nothing to turn off because there is nothing there.
- **No phone-home.** The desktop never contacts us.
- **No bundled account.** No sign-in, no subscription, no store.
- **No advertising**, and no "recommended" apps you did not ask for.

This is inherited from Ryoku's philosophy, and it is a real differentiator.

## What is left to you

We are a distribution, not a security product. These are your decisions:

- Full disk encryption
- Your own Secure Boot key
- Whether to use `mitigations=off`
- Firewall rules
- Which third-party repositories you trust

## Reporting a security problem

We will have a published address for security reports, separate from the public issue tracker, with a stated response time. That gets written down before the first release.

## What could go wrong

- **A vulnerability in a Rust program we wrote.** Rust removes memory-safety bugs, not logic bugs. A mistake in our IPC code is still a mistake.
- **A dependency with a vulnerability.** We vendor everything, which means we also own patching it.
- **The proprietary NVIDIA driver.** Out of our control, and a known source of problems.
- **Secure Boot adds friction.** A kernel update that is not signed will not boot. Our update tool signs it, but people who manage their own kernels need to know this.

## Next

- [Installing](Installing.md)
- [App support](App%20support.md)
