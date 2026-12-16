
/* Background_DigitalRain::SetupFromTile(Tile*) */

void __thiscall Background_DigitalRain::SetupFromTile(Background_DigitalRain *this,Tile *param_1)

{
  short sVar1;
  
  if (((param_1 != (Tile *)0x0) && (*(long *)(param_1 + 0x28) != 0)) &&
     (sVar1 = Tile::GetItemID(param_1), sVar1 == 0x1ac6)) {
    ActiveBGM(this,*(int *)(*(long *)(param_1 + 0x28) + 0x34) != 0);
    return;
  }
  return;
}

