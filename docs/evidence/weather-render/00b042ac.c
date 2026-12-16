
/* Background_Spooky::LaunchBats(CL_Vec2<float>) */

void __thiscall Background_Spooky::LaunchBats(Background_Spooky *this,float *param_2)

{
  int iVar1;
  long lVar2;
  long lVar3;
  float *pfVar4;
  int iVar5;
  float fVar6;
  float fVar7;
  float fVar8;
  float fVar9;
  float fVar10;
  float fVar11;
  float fVar12;
  float fVar13;
  
  fVar12 = *(float *)(this + 0x24);
  fVar10 = *param_2;
  fVar11 = (*(float *)(this + 0x20) * 0.00390625) / 3.0;
  fVar6 = (float)RandomRangeFloat(fVar11 * 105.0,fVar11 * 202.0);
  fVar7 = (float)RandomRangeFloat(fVar11 * 27.0,fVar11 * 128.0);
  fVar8 = (float)RandomRangeFloat(180.0,360.0);
  iVar1 = RandomRange(5,0x32);
  if (0 < iVar1) {
    fVar13 = 0.0;
    iVar5 = 0;
    do {
      lVar2 = *(long *)(this + 0x298);
      lVar3 = 0;
      pfVar4 = (float *)(lVar2 + 8);
      do {
        if (*pfVar4 < 0.0) {
          fVar9 = (float)RandomRangeFloat(-15.0,15.0);
          SpookyBat::Init((SpookyBat *)(lVar2 + lVar3 * 0x28),
                          fVar6 + fVar11 * (fVar10 * -0.03 + 128.0),
                          fVar12 * 0.75 + fVar7 + fVar11 * -256.0,fVar8 + fVar9,fVar13);
          fVar9 = (float)RandomRangeFloat(0.0,0.2);
          fVar13 = fVar13 + fVar9;
          break;
        }
        lVar3 = lVar3 + 1;
        pfVar4 = pfVar4 + 10;
      } while (lVar3 < 0x32);
      iVar5 = iVar5 + 1;
    } while (iVar5 != iVar1);
  }
  return;
}

