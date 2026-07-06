import { Body, Controller, Get, Param, Post } from '@nestjs/common';
import { IssuersService } from './issuers.service';
import { RegisterIssuerDto } from './dto/issuers.dto';

@Controller('issuers')
export class IssuersController {
  constructor(private readonly issuersService: IssuersService) {}

  @Post()
  register(@Body() dto: RegisterIssuerDto) {
    return this.issuersService.registerIssuer(dto.issuerAddress, dto.name);
  }

  @Get(':address/registered')
  isRegistered(@Param('address') address: string) {
    return this.issuersService.isRegistered(address);
  }
}
