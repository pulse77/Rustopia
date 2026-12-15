/* Background_Treasure::Update() */

void __thiscall Background_Treasure::Update(Background_Treasure *this)

{
  TreasureHaze *this_00;
  long lVar1;
  long lVar2;
  int iVar3;
  ulong uVar4;
  int iVar5;

  (**(code **)(**(long **)(this + 0x120) + 0x18))();
  lVar1 = GetApp();
  iVar3 = (int)(*(float *)(lVar1 + 0x1108) * 30.0);
  iVar5 = 0x1e;
  if (iVar3 < 0x1f) {
    iVar5 = iVar3;
  }
  *(int *)(this + 0x1b8) = iVar5;
  lVar2 = GetApp();
  lVar1 = *(long *)(this + 0x1a0);
  if (*(long *)(this + 0x1a8) != lVar1) {
    iVar5 = *(int *)(lVar2 + 0x308);
    uVar4 = 0;
    do {
      this_00 = (TreasureHaze *)(lVar1 + uVar4 * 0x40);
      this_00[0x32] = (TreasureHaze)((uint)uVar4 <= *(uint *)(this + 0x1b8));
      TreasureHaze::Update(this_00,(float)iVar5 / 1000.0);
      lVar1 = *(long *)(this + 0x1a0);
      uVar4 = (ulong)((uint)uVar4 + 1);
    } while (uVar4 < (ulong)(*(long *)(this + 0x1a8) - lVar1 >> 6));
  }
  return;
}
