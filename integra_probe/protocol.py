"""Pure, hardware-independent Integra protocol helpers.

This module intentionally performs no USB I/O. It only models values observed
from public research and validates data before a future transport layer uses it.
"""

from dataclasses import dataclass
import re

INTEGRA_CODE = "ZV901"
INTEGRA_IDENTITY_PREFIX = "E3T ZV901"
USB_VENDOR_ID = 0x2CA3
USB_PRODUCT_ID_STOCK = 0x0020
DISPLAY_INTERFACE = "MI_04"
BULK_OUT_ENDPOINT = 0x04
BULK_IN_ENDPOINT = 0x85
MAX_SAFE_FRAME_BYTES = 56_000


@dataclass(frozen=True)
class IntegraIdentity:
    raw: str
    model_code: str | None
    firmware_hint: str | None = None

    @property
    def is_integra(self) -> bool:
        return self.model_code == INTEGRA_CODE


def parse_identity(raw: str | bytes) -> IntegraIdentity:
    """Parse a read-only identity reply without assuming a transport."""
    if isinstance(raw, bytes):
        text = raw.decode("utf-8", errors="replace")
    else:
        text = raw
    text = text.strip("\\x00\\r\\n ")
    match = re.search(r"\\bE3T\\s+(ZV\\d{3})\\b", text, re.IGNORECASE)
    code = match.group(1).upper() if match else None
    firmware = None
    version = re.search(r"(?:fw|firmware|ver(?:sion)?)\\s*[:=]?\\s*([0-9.]+)", text, re.I)
    if version:
        firmware = version.group(1)
    return IntegraIdentity(raw=text, model_code=code, firmware_hint=firmware)


def validate_frame_size(size: int, limit: int = MAX_SAFE_FRAME_BYTES) -> None:
    """Reject unsafe encoded-frame sizes before a future sender transmits them."""
    if size < 0:
        raise ValueError("frame size cannot be negative")
    if limit <= 0:
        raise ValueError("frame limit must be positive")
    if size > limit:
        raise ValueError(f"encoded frame exceeds safety limit: {size} > {limit}")
