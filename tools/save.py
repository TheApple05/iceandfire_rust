"""Issue one local Horizon save. Use IAF_SAVE_TRACE=1 and capture this game's stderr."""
import argparse
import json
import re
import socket
import time
from pathlib import Path


NO_ANSWER = "the integrated server stopped or did not answer within 10 s (the game log says which)"
RECEIPT = re.compile(rb"iceandfire:save (\d+) (\d+) (start|complete)")


def request(control):
    endpoint = json.loads(control.read_text(encoding="utf-8"))
    token = endpoint["token"]
    if not isinstance(token, str) or not token or any(ch.isspace() for ch in token):
        raise ValueError("Invalid control descriptor")
    with socket.create_connection(("127.0.0.1", int(endpoint["port"])), timeout=45) as sock:
        with sock.makefile("rb") as stream:
            sock.sendall(f"auth {token}\n".encode("ascii"))
            if json.loads(stream.readline()).get("ok") is not True:
                raise RuntimeError("Horizon rejected the control connection")
            sock.sendall(b"save\n")
            return json.loads(stream.readline())


def save(control, log, grace=60):
    """Use an exclusive test session. No other saves, pauses or shutdowns during this call."""
    with log.open("rb") as stream:
        stream.seek(0, 2)
        reply = request(control)
        late = reply.get("error") == NO_ANSWER
        if not late and reply.get("ok") is not True:
            raise RuntimeError(reply.get("error", "Missing save acknowledgement"))

        deadline = time.monotonic() + grace
        cycle = None
        complete = False
        pending = b""
        while True:
            lines = (pending + stream.read()).split(b"\n")
            pending = lines.pop()
            for line in lines:
                if line.startswith((b"Ice and Fire could not save Myrmex", b"Ice and Fire could not load Myrmex")):
                    raise RuntimeError("Myrmex colony storage failed. Check the game log.")
                match = RECEIPT.fullmatch(line.rstrip(b"\r"))
                if not match:
                    continue
                pid, number, stage = match.groups()
                if stage == b"start" and cycle is None:
                    cycle = pid, number
                elif stage == b"complete" and cycle == (pid, number) and not complete:
                    complete = True
                else:
                    raise RuntimeError("Overlapping or mismatched saves. Check the game log.")
            if complete or not late:
                return {"ok": True, "late": late}
            # Never accept a future, unrelated save if this one was not admitted.
            if cycle is None:
                raise RuntimeError("No blocking save started before timeout. Check IAF_SAVE_TRACE and the game log.")
            if time.monotonic() >= deadline:
                raise TimeoutError("No matching world_saved receipt. The save is unconfirmed.")
            time.sleep(0.1)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("control", type=Path, help="Private descriptor from --control-socket")
    parser.add_argument("log", type=Path, help="This process's redirected stderr log")
    args = parser.parse_args()
    print(json.dumps(save(args.control, args.log)))
