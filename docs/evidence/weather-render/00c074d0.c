/* WARNING: Removing unreachable block (ram,0x00c07690) */
/* Background_IceAge::Update() */

void __thiscall Background_IceAge::Update(Background_IceAge *this)

{
  uint uVar1;
  BaseApp *this_00;
  uint uVar2;
  long lVar3;
  long lVar4;
  ulong uVar5;
  float fVar6;
  float fVar7;
  float local_a8;
  float local_a0;

  Background_Customizable::Update((Background_Customizable *)this);
  GetScreenRect();
  lVar4 = *(long *)(this + 0x228);
  lVar3 = *(long *)(this + 0x220);
  if (lVar4 != lVar3) {
    uVar5 = 0;
    fVar7 = (local_a0 - local_a8) * 0.0009765625;
    do {
      if (*(char *)(lVar3 + uVar5 * 0x428 + 0x3f4) != '\0') {
        uVar1 = *(uint *)(lVar3 + uVar5 * 0x428 + 0x3ec);
        this_00 = (BaseApp *)GetBaseApp();
        BaseApp::GetActiveTimingSystem(this_00);
        uVar2 = GetTick();
        fVar6 = sinf(((float)uVar5 * ((float)uVar2 / 1000.0)) / 100.0);
        lVar3 = *(long *)(this + 0x220);
        lVar4 = lVar3 + uVar5 * 0x428;
        *(uint *)(lVar4 + 0x3ec) = (int)((fVar6 * 0.5 + 0.5) * 32.0 + 96.0) + (uVar1 & 0xffffff00);
        *(float *)(lVar4 + 0x134) = fVar7 * fVar6 * 0.000125 + *(float *)(lVar4 + 0x134);
        *(float *)(lVar4 + 8) = fVar7 * fVar6 * 0.0015 + *(float *)(lVar4 + 8);
        *(float *)(lVar4 + 0xc) = *(float *)(lVar4 + 0xc) + fVar7 * fVar6 * -0.015;
        lVar4 = *(long *)(this + 0x228);
      }
      uVar5 = (ulong)((int)uVar5 + 1);
    } while (uVar5 < (ulong)((lVar4 - lVar3 >> 3) * 0x133f84cfe133f84d));
  }
  return;
}
