# ***
#
# Hyphos
#
# SPDX-License-Identifier: Apache-2.0
#
# ***


"""Protocol-shaped motion types, demoted here as an escape hatch.

`NodeHandle.configure` takes the flat `hyphos.motion.StepperConfig` instead of
`Configuration`; these nested wire types remain reachable for advanced or
interop use, not because the primary `hyphos.motion` surface needs them.
"""

# === Imports === #

# Standard Library Imports
# Third Party Imports
# Local Imports
# ***

#

# Hyphos

#

# SPDX-License-Identifier: Apache-2.0

#

# ***
from hyphos._native import Configuration as Configuration
from hyphos._native import Limits as Limits
from hyphos._native import Mechanics as Mechanics
from hyphos._native import Microsteps as Microsteps
from hyphos._native import Power as Power
from hyphos._native import Settings as Settings
from hyphos._native import StepperConfiguration as StepperConfiguration

# Type Checking Imports

# === Public Exports === #

__all__ = [
    "Configuration",
    "Limits",
    "Mechanics",
    "Microsteps",
    "Power",
    "Settings",
    "StepperConfiguration",
]

# === Constants === #

# === Types === #

# === Classes === #

# === Public Functions === #

# === Private Functions === #

# === Entry Point === #
