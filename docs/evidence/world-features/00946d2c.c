/* TileExtra::CheckWeatherCycle(int&) */

undefined8 __thiscall TileExtra::CheckWeatherCycle(TileExtra *this,int *param_1)

{
  TileExtra TVar1;
  uint uVar2;
  BaseApp *this_00;
  undefined8 uVar3;

  *param_1 = 0;
  uVar2 = (byte)this[9] >> 2 & 1;
  *param_1 = uVar2;
  TVar1 = this[9];
  uVar2 = uVar2 + ((byte)TVar1 >> 3 & 1) + ((byte)TVar1 >> 4 & 1);
  if (((byte)TVar1 & 0x18) != 0) {
    *param_1 = uVar2;
  }
  if (uVar2 < 2) {
    uVar3 = 0;
  }
  else {
    this_00 = (BaseApp *)GetBaseApp();
    BaseApp::GetActiveTimingSystem(this_00);
    uVar2 = GetTick();
    if (uVar2 < (uint)(*(int *)(this + 0x34) + *(int *)(this + 0xc) * 1000)) {
      uVar3 = 0;
    }
    else {
      *(uint *)(this + 0x34) = uVar2;
      uVar3 = 1;
    }
  }
  return uVar3;
}
