#!/usr/bin/env python3
"""One public API request; a short report; no model, account access or background loop."""
import argparse
from datetime import datetime, timedelta, timezone
import fcntl
import json
import os
from pathlib import Path
import subprocess
import time

SITE = "https://codex-resets.com/"
API = SITE + "api/v1/status"
KST = timezone(timedelta(hours=9))
ROOT = Path(__file__).resolve().parents[2]
STATE = ROOT / ".xavi/tools/codex-reset-report"


def timestamp(value):
    if not isinstance(value, str):
        raise ValueError("timestamp requires a string")
    result = datetime.fromisoformat(value.replace("Z", "+00:00"))
    if result.tzinfo is None:
        raise ValueError("timestamp requires a timezone")
    return result


def date_text(value):
    return value.astimezone(KST).strftime("%m/%d %H:%M KST")


def summarize(payload, now):
    data = payload["data"]
    scheduled = data.get("scheduled_reset")
    if scheduled:
        kind = "Banked " if scheduled["reset_type"] == "banked" else ""
        due = scheduled.get("scheduled_for")
        if not due:
            result = f"{kind}reset announced · time unspecified"
        elif timestamp(due) > now:
            result = f"{kind}reset announced: by {date_text(timestamp(due))}"
        else:
            result = f"Announced time {date_text(timestamp(due))} passed · completion unconfirmed"
    elif (watch := data.get("active_watch")) and timestamp(watch["expires_at"]) > now:
        window = " ".join(watch["forecast_window"].split())[:100]
        chance = watch.get("reset_chance_percent")
        result = f"Site forecast: {window}" + (f" · {chance}%" if chance is not None else "")
    else:
        stats = data["stats"]
        last, interval = stats.get("last_reset_at"), stats.get("avg_interval_days")
        if last and isinstance(interval, (int, float)) and 0 < interval < 365:
            estimate = timestamp(last) + timedelta(days=interval)
            result = (f"No announcement · simple-average estimate around {date_text(estimate)} (low confidence)"
                      if estimate > now else "No announcement · average interval passed; next date difficult to estimate")
        else:
            result = "No announcement · insufficient evidence to estimate a date"
    generated = timestamp(payload["meta"]["generated_at"])
    if now - generated > timedelta(hours=2):
        result += f" · data timestamp {date_text(generated)}"
    return f"Codex public reset | {result} | {SITE}"


def fetch():
    result = subprocess.run(
        ["/usr/bin/curl", "-fsS", "--max-time", "8", "--max-filesize", "65536", API],
        capture_output=True, check=True, timeout=10,
    )
    return json.loads(result.stdout)


def read_json(path):
    try:
        value = json.loads(path.read_text())
        return value if isinstance(value, dict) else {}
    except (OSError, ValueError):
        return {}


def write_json(path, value):
    path.parent.mkdir(parents=True, exist_ok=True)
    temporary = path.with_suffix(f".{os.getpid()}.tmp")
    temporary.write_text(json.dumps(value, ensure_ascii=False) + "\n")
    temporary.replace(path)


def report(now, loader=fetch):
    try:
        return summarize(loader(), now)
    except (OSError, ValueError, KeyError, TypeError, AttributeError, OverflowError,
            subprocess.SubprocessError):
        return f"Codex public reset | Query failed · no forecast for this hour | {SITE}"


def on_activity(directory, now, loader=fetch):
    if read_json(directory / "config.json").get("enabled") is not True:
        return None
    with (directory / "activity.lock").open("a") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            return None
        hour = int(now.timestamp()) // 3600
        state = read_json(directory / "state.json")
        if isinstance(state.get("hour"), int) and state["hour"] >= hour:
            return None
        # Claim before requesting, so simultaneous hooks and failures do not repeat the request.
        state = {"hour": hour, "checked_at": now.isoformat(), "report": None}
        write_json(directory / "state.json", state)
        state["report"] = report(now, loader)
        write_json(directory / "state.json", state)
        return state["report"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", nargs="?", default="report",
                        choices=["report", "hook", "enable", "disable", "status"])
    action = parser.parse_args().action
    now = datetime.now(timezone.utc)
    if action in ("enable", "disable"):
        if action == "enable":
            write_json(STATE / "state.json", {"hour": int(time.time()) // 3600})
        write_json(STATE / "config.json", {"enabled": action == "enable"})
        print("Reporting starts with the first activity after the next clock hour while in use." if action == "enable" else "Automatic reporting is disabled.")
    elif action == "status":
        print(json.dumps({"enabled": read_json(STATE / "config.json").get("enabled", False),
                          "last_check": read_json(STATE / "state.json")}, ensure_ascii=False))
    else:
        message = on_activity(STATE, now) if action == "hook" else report(now)
        if message:
            print(message)


if __name__ == "__main__":
    main()
