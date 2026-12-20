"""Music studio and vinyl listening room, fifty hand-built props."""
from .music_studio_ground import *
from .music_studio_small import *

SERIES_LABEL = '音乐工作室与黑胶影音'


def build():
    # Keep the registry explicit so every catalogue item is an independent model.
    music_upright_piano(); music_piano_bench(); music_cello_stand(); music_drum_kit()
    music_synth_stand(); music_dj_booth(); music_guitar_amp_stack(); music_hifi_tower_speaker()
    music_vintage_mic_stand(); music_triple_guitar_rack(); music_alto_sax_stand(); music_mixing_desk()
    music_vinyl_library(); music_sheet_music_stand(); music_acoustic_screen(); music_conga_drums()
    music_marimba_stand(); music_listening_sofa(); music_reel_to_reel_console(); music_vinyl_record_rug()
    music_musician_stool(); music_award_showcase()
    music_turntable(); music_tube_amplifier(); music_mini_mixer(); music_beat_pad()
    music_metronome(); music_trumpet_case(); music_violin_display(); music_ukulele_stand()
    music_cassette_deck(); music_podcast_mic(); music_accordion(); music_guitar_pedals()
    music_harmonica_box(); music_kalimba(); music_flight_case(); music_vinyl_crate()
    music_handcrank_box(); music_mini_amp_speaker()
    music_wall_electric_guitar(); music_acoustic_hex_panels(); music_gold_record_plaque()
    music_neon_note_sign(); music_concert_poster(); music_vinyl_wall_clock(); music_cable_headphone_rack()
    music_stage_truss_lights(); music_vinyl_halo_pendant(); music_acoustic_cloud_light()
