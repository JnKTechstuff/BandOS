"""Deterministic simulator for BandOS Integra preparation tests."""

from dataclasses import dataclass, field
from .protocol import IntegraIdentity, parse_identity, validate_frame_size


@dataclass
class SimulatedIntegra:
    identity_reply: str = "E3T ZV901 AC simulated"
    connected: bool = False
    virtual_flight: bool = False
    sent_frames: list[int] = field(default_factory=list)

    def connect(self) -> IntegraIdentity:
        self.connected = True
        return parse_identity(self.identity_reply)

    def enter_virtual_flight(self) -> None:
        if not self.connected:
            raise RuntimeError("simulator is not connected")
        self.virtual_flight = True

    def send_encoded_frame(self, size: int) -> None:
        if not self.connected or not self.virtual_flight:
            raise RuntimeError("Virtual Flight is not active")
        validate_frame_size(size)
        self.sent_frames.append(size)

    def disconnect(self) -> None:
        self.virtual_flight = False
        self.connected = False
