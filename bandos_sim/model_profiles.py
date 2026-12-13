"""Model profiles keep shared APIs separate from model-specific backends."""

from dataclasses import dataclass
import re


@dataclass(frozen=True)
class ModelProfile:
    code: str
    name: str
    transport_family: str
    status: str
    known_capabilities: tuple[str, ...]
    experimental: bool = True


PROFILES = {
    "ZV900": ModelProfile("ZV900", "DJI Goggles 2", "stock-virtual-flight", "comparison-reference", ("identity.read", "display.bridge")),
    "ZV901": ModelProfile("ZV901", "DJI Goggles Integra", "stock-virtual-flight", "primary-hardware-target", ("identity.read", "display.bridge")),
    "ZV902": ModelProfile("ZV902", "DJI Goggles 3", "adb-receiver-research", "research-reference", ("identity.read", "display.receiver", "radio.research")),
    "ZV300": ModelProfile("ZV300", "DJI Goggles N3", "adb-sdr-research", "research-reference", ("identity.read", "radio.research", "analog.research")),
}


def profile_for_code(code: str) -> ModelProfile | None:
    return PROFILES.get(code.upper())


def profile_for_identity(identity: str) -> ModelProfile | None:
    match = re.search(r"\bE3T\s+(ZV\d{3})\b", identity, re.IGNORECASE)
    return profile_for_code(match.group(1)) if match else None
