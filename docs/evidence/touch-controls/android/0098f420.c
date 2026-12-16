/* GameLogicComponent::GetBestWorldZoomForThisScreenSize() */
undefined4 GameLogicComponent::GetBestWorldZoomForThisScreenSize(void)
{
  int iVar1;
  float fVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  iVar1 = GetScreenSizeX();
  if ((iVar1 != 0x140) || (iVar1 = GetScreenSizeY(), iVar1 != 0x1e0)) {
    iVar1 = GetScreenSizeX();
    uVar3 = 0x40000000;
                    /* try { // try from 0098f45c to 00a8f5fb has its CatchHandler @ 0098f340 */
    if ((iVar1 != 0x1e0) || (iVar1 = GetScreenSizeY(), uVar3 = 0x40000000, iVar1 != 0x140))
    goto LAB_0098f464;
  }
  uVar3 = 0x3f800000;
LAB_0098f464:
  iVar1 = GetDevicePixelsPerInchDiagonal();
  uVar4 = 0x40000000;
  if (iVar1 < 0x12d) {
    uVar4 = uVar3;
  }
  fVar2 = (float)GetScreenSizeXf();
  uVar3 = 0x40800000;
  if (fVar2 <= 1600.0) {
    uVar3 = uVar4;
  }
  iVar1 = GetScreenSizeX();
  if (((iVar1 == 0x140) && (iVar1 = GetScreenSizeY(), iVar1 == 0xf0)) ||
     ((iVar1 = GetScreenSizeX(), iVar1 == 0xf0 && (iVar1 = GetScreenSizeY(), iVar1 == 0x140)))) {
    uVar3 = 0x3f4ccccd;
  }
  return uVar3;
}