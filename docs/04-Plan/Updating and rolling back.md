# Updating and rolling back

**Getting new versions, and getting out of a bad one.**

## Updating

Aster follows Arch's rolling release. There is no version to upgrade *to* — there is only "now".

```
aster update
```

**What it does:**

1. Syncs the package databases.
2. Shows you what changed — and asks before anything risky.
3. Updates the packages.
4. Rebuilds the initramfs and the **UKI**, and re-signs it.
5. Keeps the **previous UKI** as a fallback.

**One command.** Nothing else to remember. No separate "update the kernel" step, no "regenerate the boot image" step. That is a difference you feel every single time you update.

## What if an update breaks something?

Three layers of safety, in order of how often you will use them:

### 1. Restart into the old kernel

The boot menu keeps the **last two** working images. If the new kernel does not like your hardware, pick the old one from the menu. No reinstall, no panic.

### 2. Roll back the whole system

Arch's filesystem snapshots (or Btrfs snapshots, if you use Btrfs) let you go back to before the update.

```
aster rollback
```

This works on the snapshot-capable filesystems. On others, you need to set them up first — the installer offers to.

### 3. Roll back to Arch itself

Because we never modify an upstream package, and we keep our boot entry separate, you can always boot into your original Arch install. Nothing of ours touches it.

## What about a broken update that installs fine?

Some updates break things without breaking the boot — a setting that changed, a theme that looks wrong, a keybinding that moved.

**Our answer: keep user settings separate from system settings.** An update replaces the system files and never touches your settings. If something looks wrong, you change the setting, not reinstall.

And for the times when a new system version genuinely is worse: the release channel system (below).

## Release channels

| Channel | For | How often |
|---|---|---|
| **stable** | Most people | Every Arch sync, after testing |
| **unstable** | People who want the newest thing | As soon as it passes the automated checks |
| **experimental** | Developers and people reporting bugs | Continuously |

Switching is one setting. The same way Arch's `testing` repository works, but simpler.

## How we know an update is good

**Every update goes through a machine before it reaches stable.**

1. The automated tests run: the build, the benchmarks, the boot test, the memory soak.
2. A virtual machine boots the new image and the login screen appears.
3. A set of real applications is launched and checked.

**If the boot gets slower, or the memory grows, the update does not go to stable.**

## The compatibility check, every day

Separate from updates: every day, a job installs upstream Arch's package set into a clean machine and compares it against Aster's.

**If we have drifted from Arch, the build fails.** This is the check behind promise #1.

## What could go wrong

- **A package update breaks the desktop.** The boot fallback and the snapshot rollback exist for this.
- **The UKI fails to sign** (say, a key expired). The update stops and says so, rather than leaving you with an unbootable machine.
- **A user is on a filesystem without snapshots.** Then rollback means a reinstall. The installer offers to set up Btrfs, but it is the user's choice.

## Next

- [Installing](Installing.md)
- [App support](App%20support.md)
