
/* Background::OnAudioEnabled() */

void __thiscall Background::OnAudioEnabled(Background *this)

{
  LoopingSound::SetDisabled((LoopingSound *)(this + 0x40),false);
  return;
}

