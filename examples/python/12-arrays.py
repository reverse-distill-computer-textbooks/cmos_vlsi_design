class Ring:
    def __init__(self, n):
        assert n > 0
        self.slots = [None]*n
        self.head = self.size = 0
    def push(self,x):
        if self.size == len(self.slots):
            return False
        self.slots[(self.head+self.size) % len(self.slots)] = x
        self.size += 1
        return True
    def pop(self):
        if not self.size:
            return None
        value = self.slots[self.head]
        self.head = (self.head+1) % len(self.slots)
        self.size -= 1
        return value

ring = Ring(2)
assert ring.pop() is None
assert ring.push(1) and ring.push(2) and not ring.push(3)
assert ring.pop() == 1 and ring.push(3)
assert [ring.pop(),ring.pop(),ring.pop()] == [2,3,None]
print("Capacity, wraparound and arrival-order delivery verified.")
