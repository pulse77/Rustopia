
/* SinPulseByMS(int) */

float SinPulseByMS(int param_1)

{
  uint uVar1;
  long lVar2;
  double dVar3;
  
  lVar2 = GetBaseApp();
  uVar1 = 0;
  if (param_1 != 0) {
    uVar1 = *(uint *)(lVar2 + 0x2ec) / (uint)param_1;
  }
  dVar3 = (double)((float)(int)(*(uint *)(lVar2 + 0x2ec) - uVar1 * param_1) / (float)param_1) *
          3.141592653589793;
  dVar3 = sin(dVar3 + dVar3);
  return (float)dVar3;
}

