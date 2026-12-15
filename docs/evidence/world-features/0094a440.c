/* World::GetActiveWeatherType() */

short __thiscall World::GetActiveWeatherType(World *this)

{
  short sVar1;

  sVar1 = *(short *)(this + 0x78);
  if (sVar1 == 0) {
    sVar1 = *(short *)(this + 0x74);
  }
  return sVar1;
}
