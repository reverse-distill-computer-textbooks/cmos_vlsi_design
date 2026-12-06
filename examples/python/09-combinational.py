class DynamicNand:
    def __init__(self):
        self.node = None
    def precharge(self):
        self.node = True
    def evaluate(self, a,b):
        assert self.node is not None
        self.node = self.node and not (a and b)
        return self.node

gate = DynamicNand()
gate.precharge()
assert gate.evaluate(False, True)
assert not gate.evaluate(True, True)
assert not gate.evaluate(False, True)
gate.precharge()
assert gate.evaluate(False, True)
print("Discharged dynamic node needs precharge to return high.")
