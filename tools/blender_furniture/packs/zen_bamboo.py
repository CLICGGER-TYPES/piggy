"""Zen bamboo onsen and Japanese garden furniture series."""

SERIES_LABEL = '日式温泉与和风竹林'


def build():
    # Keep each sculpt in a separate source module so every catalog item has
    # an explicit hand-authored construction function and remains reviewable.
    from packs.zen_bamboo_ground_a_motifs import build as ground_a
    from packs.zen_bamboo_ground_b_motifs import build as ground_b
    from packs.zen_bamboo_items_motifs import build as props

    ground_a()
    ground_b()
    props()
