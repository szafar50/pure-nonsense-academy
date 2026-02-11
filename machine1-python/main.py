from fastapi import FastAPI
import os
import signal
import time

app = FastAPI()

# SAFE NONSENSE ENDPOINTS (no external dependencies)
@app.get("/nonsense")
def chaos():
    return {"status": "pure nonsense", "temperature": -24}

@app.get("/crash")
def crash():
    raise Exception("💥 Frozen in -24°C chaos 💥")

@app.get("/kill-hard")
def kill_hard():
    os.kill(os.getpid(), signal.SIGKILL)

@app.get("/hang-forever")
def hang_forever():
    time.sleep(300)
    return {"status": "woke up after 5 minutes"}

# MEMORY LEAK (use cautiously)
leak_bucket = []
@app.get("/memory-leak")
def memory_leak():
    global leak_bucket
    leak_bucket.append("nonsense" * 10000)
    return {"status": "leaking", "bucket_size": len(leak_bucket)}
