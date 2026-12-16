
/* Background::OnAudioDisabled() */

void __thiscall Background::OnAudioDisabled(Background *this)

{
  LoopingSound::SetDisabled((LoopingSound *)(this + 0x40),true);
  return;
}

