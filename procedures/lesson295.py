from concurrent.futures import ThreadPoolExecutor
from urllib.request import urlopen
from time import perf_counter
def probe(_):
    start = perf_counter()
    with urlopen("http://127.0.0.1:8000/up", timeout=5) as r:
        status = r.status
    return status, round((perf_counter()-start)*1000, 2)
with ThreadPoolExecutor(max_workers=4) as pool:
    print(list(pool.map(probe, range(20))))
